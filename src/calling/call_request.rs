//! Requests a call makes of the calling service, prepared while the caller
//! holds the call and sent without it (review perf L4, TASK-0490).
//!
//! The desktop keeps its calls behind one lock; a request awaited under it
//! held up everything else about the calls (roster updates, re-offers,
//! ends) for as long as the network took. So a call's methods prepare a
//! request from the call (its link, token, body and HTTP client, cloned)
//! and hand it back to be sent once the lock is let go:
//!
//! - [`Request`]: a request that only reads the call (the lobby, muting
//!   someone, a role, park, transfer…);
//! - [`Op`]: an operation that changes the call (hold and resume, re-offers
//!   and re-answers, published states, content sharing): its request
//!   resolves to what applies the reply to the call, done under the lock
//!   again;
//! - [`OpQueue`]: each call's turn for its operations, so they keep their
//!   order (a resume after its hold, a re-answer after our re-offer) without
//!   the caller's lock.

use anyhow::Result;
use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;

/// A call request that owns everything it sends: awaiting it needs no
/// access to the call.
pub type Request<T> = Pin<Box<dyn Future<Output = Result<T>> + Send + 'static>>;

/// A request whose preparation failed (no link for it, not in a meeting):
/// it fails at once when awaited.
pub fn failed<T: Send + 'static>(e: anyhow::Error) -> Request<T> {
    Box::pin(std::future::ready(Err(e)))
}

/// What applies an operation's reply to its call.
pub type Apply<C, T> = Box<dyn FnOnce(&mut C) -> Applied<C, T> + Send>;

/// An operation's reply applied to its call: its outcome, or a further
/// step to send without the call and apply in turn (a re-answer's new
/// media session connects between the two).
#[must_use]
pub enum Applied<C, T> {
    Done(Result<T>),
    Then(Op<C, T>),
}

/// A call operation that changes the call: prepared from it, sent without
/// it, then applied to it ([`Op::send`], then the [`Apply`] it gives on the
/// call found again, as long as it gives [`Applied::Then`]). [`Op::run`]
/// does it all on a call held throughout (the command line, tests).
#[must_use = "an operation does nothing until it is sent and applied"]
pub struct Op<C, T>(
    Pin<Box<dyn Future<Output = Apply<C, T>> + Send + 'static>>,
    /// Its preparation failed ([`Op::fail`]): nothing goes out.
    bool,
);

impl<C: 'static, T: 'static> Op<C, T> {
    /// `request`, then `apply` with its outcome.
    pub fn new<R: Send + 'static>(
        request: impl Future<Output = Result<R>> + Send + 'static,
        apply: impl FnOnce(&mut C, Result<R>) -> Result<T> + Send + 'static,
    ) -> Self {
        Self::staged(request, move |call, reply| {
            Applied::Done(apply(call, reply))
        })
    }

    /// `request`, then `apply`, which may go on with another step.
    pub fn staged<R: Send + 'static>(
        request: impl Future<Output = Result<R>> + Send + 'static,
        apply: impl FnOnce(&mut C, Result<R>) -> Applied<C, T> + Send + 'static,
    ) -> Self {
        Op(
            Box::pin(async move {
                let reply = request.await;
                Box::new(move |call: &mut C| apply(call, reply)) as Apply<C, T>
            }),
            false,
        )
    }

    /// The same operation on what holds `C` (a call holding its media
    /// session).
    pub fn map_call<D: 'static>(self, project: fn(&mut D) -> &mut C) -> Op<D, T> {
        let failed = self.1;
        Op(
            Box::pin(async move {
                let apply = self.0.await;
                Box::new(move |outer: &mut D| match apply(project(outer)) {
                    Applied::Done(r) => Applied::Done(r),
                    Applied::Then(next) => Applied::Then(next.map_call(project)),
                }) as Apply<D, T>
            }),
            failed,
        )
    }

    /// The same operation, its outcome then read off the call it was
    /// applied to (in the same turn, wherever the caller found that call).
    pub fn then_on_call<U: 'static>(
        self,
        f: impl FnOnce(&mut C, T) -> Result<U> + Send + 'static,
    ) -> Op<C, U> {
        let failed = self.1;
        Op(
            Box::pin(async move {
                let apply = self.0.await;
                Box::new(move |call: &mut C| match apply(call) {
                    Applied::Done(r) => Applied::Done(r.and_then(|t| f(call, t))),
                    Applied::Then(next) => Applied::Then(next.then_on_call(f)),
                }) as Apply<C, U>
            }),
            failed,
        )
    }

    /// A request that changes nothing on the call afterwards (its order is
    /// what matters: a published state's sequence number).
    pub fn request(request: impl Future<Output = Result<T>> + Send + 'static) -> Self
    where
        T: Send,
    {
        Self::new(request, |_, reply| reply)
    }

    /// Nothing to send: only `apply` (a resume of a call held only here).
    pub fn local(apply: impl FnOnce(&mut C) -> Result<T> + Send + 'static) -> Self {
        Op(
            Box::pin(std::future::ready(
                Box::new(move |call: &mut C| Applied::Done(apply(call))) as Apply<C, T>,
            )),
            false,
        )
    }

    /// An operation whose preparation failed: applying it gives the error.
    pub fn fail(e: anyhow::Error) -> Self {
        let mut op = Self::local(move |_| Err(e));
        op.1 = true;
        op
    }

    /// Whether its preparation failed (nothing goes out): what the caller
    /// set up for its reply isn't needed.
    pub fn is_failed(&self) -> bool {
        self.1
    }

    /// Send the request (without the call); apply what it gives to the
    /// call afterwards.
    pub async fn send(self) -> Apply<C, T> {
        self.0.await
    }

    /// Send and apply, step by step, on a call held throughout.
    pub async fn run(self, call: &mut C) -> Result<T> {
        let mut op = self;
        loop {
            match (op.0.await)(call) {
                Applied::Done(r) => return r,
                Applied::Then(next) => op = next,
            }
        }
    }
}

/// A call's operation queue: operations that change the call take a turn
/// here before they are prepared and keep it until their reply is applied,
/// first come first served (Tokio's mutex is fair). One per call; clones
/// share it.
#[derive(Clone, Default)]
pub struct OpQueue(
    Arc<tokio::sync::Mutex<()>>,
    /// Bumped each time the call is held from outside its own operations
    /// (a waiting call taken): a Resume sent before that doesn't unhold it.
    Arc<std::sync::atomic::AtomicU64>,
);

impl OpQueue {
    /// Wait for this call's turn.
    pub async fn turn(&self) -> tokio::sync::OwnedMutexGuard<()> {
        self.0.clone().lock_owned().await
    }

    /// The call was held from outside its operations (a waiting call was
    /// taken): a Resume already out doesn't unhold its media when it
    /// answers ([`OpQueue::hold_epoch`]).
    pub fn force_hold(&self) {
        self.1.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
    }

    /// How many times the call was held from outside its operations.
    pub fn hold_epoch(&self) -> u64 {
        self.1.load(std::sync::atomic::Ordering::SeqCst)
    }

    /// Whether both are the same call's queue (how an operation finds its
    /// call again once the reply is in).
    pub fn same(&self, other: &OpQueue) -> bool {
        Arc::ptr_eq(&self.0, &other.0)
    }
}

impl std::fmt::Debug for OpQueue {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("OpQueue")
    }
}

/// A delay before each call request named in the developer-only
/// `OST_SLOW_CALL_REQUESTS` (`<what>[,<what>…]=<ms>`, or `*=<ms>` for all;
/// [`crate::dev_env`]): a slow network for one kind of request, to check
/// that nothing else about the call waits for it.
pub(crate) async fn dev_delay(what: &str) {
    let Some(spec) = crate::dev_env_string("OST_SLOW_CALL_REQUESTS") else {
        return;
    };
    if let Some(ms) = slow_request_delay(&spec, what) {
        tracing::info!(what, ms, "OST_SLOW_CALL_REQUESTS: delaying the request");
        tokio::time::sleep(std::time::Duration::from_millis(ms)).await;
    }
}

/// The delay `spec` gives requests named `what`.
fn slow_request_delay(spec: &str, what: &str) -> Option<u64> {
    let (names, ms) = spec.rsplit_once('=')?;
    let ms = ms.trim().parse().ok()?;
    names
        .split(',')
        .map(str::trim)
        .any(|n| n == "*" || n.eq_ignore_ascii_case(what))
        .then_some(ms)
}

#[cfg(test)]
#[cfg_attr(ost_coverage, coverage(off))]
mod tests {
    use super::*;

    fn second(h: &mut (i32, i32)) -> &mut i32 {
        &mut h.1
    }

    #[tokio::test]
    async fn an_op_applies_its_reply_after_sending() {
        let mut n = 1;
        let op: Op<i32, i32> = Op::new(async { Ok(41) }, |c: &mut i32, r: Result<i32>| {
            *c += r?;
            Ok(*c)
        });
        let apply = op.send().await;
        match apply(&mut n) {
            Applied::Done(r) => assert_eq!(r.unwrap(), 42),
            Applied::Then(_) => panic!("one step"),
        }
        assert_eq!(n, 42);
        // A second step, on what holds the call.
        let op: Op<i32, i32> = Op::staged(async { Ok(1) }, |c: &mut i32, r: Result<i32>| {
            *c += r.unwrap();
            Applied::Then(Op::new(async { Ok(10) }, |c: &mut i32, r: Result<i32>| {
                *c += r?;
                Ok(*c)
            }))
        });
        let mut holder = (0, 0);
        let outer: Op<(i32, i32), i32> = op.map_call(second);
        assert_eq!(outer.run(&mut holder).await.unwrap(), 11);
        assert_eq!(holder, (0, 11));
        // Its outcome read off the call it was applied to, after every step.
        let op: Op<i32, i32> = Op::staged(async { Ok(1) }, |c: &mut i32, r: Result<i32>| {
            *c += r.unwrap();
            Applied::Then(Op::new(async { Ok(2) }, |c: &mut i32, r: Result<i32>| {
                *c += r?;
                Ok(7)
            }))
        });
        let mut m = 0;
        let read = op.then_on_call(|c: &mut i32, t| Ok((*c, t)));
        assert_eq!(read.run(&mut m).await.unwrap(), (3, 7));
        // A failed preparation reaches the caller when applied.
        let op: Op<i32, ()> = Op::fail(anyhow::anyhow!("no link"));
        assert!(op.is_failed());
        let op = op.map_call(second);
        assert!(op.is_failed());
        let mut pair = (0, 1);
        assert_eq!(op.run(&mut pair).await.unwrap_err().to_string(), "no link");
        assert!(!Op::<i32, ()>::local(|_| Ok(())).is_failed());
        let op: Op<i32, ()> = Op::local(|c| {
            *c = 0;
            Ok(())
        });
        op.run(&mut n).await.unwrap();
        assert_eq!(n, 0);
        assert!(failed::<()>(anyhow::anyhow!("x")).await.is_err());
    }

    #[tokio::test]
    async fn turns_are_taken_in_order() {
        let q = OpQueue::default();
        assert!(q.same(&q.clone()));
        assert!(!q.same(&OpQueue::default()));
        // A hold from outside shows in every clone (a Resume prepared
        // before it sees the epoch moved).
        let epoch = q.hold_epoch();
        q.clone().force_hold();
        assert_ne!(q.hold_epoch(), epoch);
        let order = Arc::new(std::sync::Mutex::new(Vec::new()));
        let first = q.turn().await;
        let mut waiting = Vec::new();
        for i in 0..3 {
            let (q, order) = (q.clone(), order.clone());
            waiting.push(tokio::spawn(async move {
                let _turn = q.turn().await;
                order.lock().unwrap().push(i);
            }));
            // Each is queued before the next asks.
            tokio::task::yield_now().await;
        }
        assert!(order.lock().unwrap().is_empty());
        drop(first);
        for w in waiting {
            w.await.unwrap();
        }
        assert_eq!(*order.lock().unwrap(), vec![0, 1, 2]);
    }

    #[test]
    fn slow_requests_are_named() {
        assert_eq!(slow_request_delay("Lobby=3000", "Lobby"), Some(3000));
        assert_eq!(
            slow_request_delay("lobby, Media descriptions=500", "Media descriptions"),
            Some(500)
        );
        assert_eq!(slow_request_delay("Lobby=3000", "Hold"), None);
        assert_eq!(slow_request_delay("*=10", "Hold"), Some(10));
        assert_eq!(slow_request_delay("Lobby", "Lobby"), None);
    }
}
