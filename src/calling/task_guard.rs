//! Tasks that end with their owner: a call's spawned tasks are aborted
//! when the handle holding them is dropped, so a call whose start fails
//! halfway (ICE or DTLS gave up, the accept was refused) leaves no task
//! reading its socket or running its timers.

use std::future::Future;
use std::pin::Pin;
use std::task::{Context, Poll};

use tokio::task::{JoinError, JoinHandle};

/// A spawned task that is aborted when this is dropped. Awaiting it waits
/// for the task, as awaiting its `JoinHandle` does.
#[derive(Debug)]
pub struct AbortOnDrop<T>(JoinHandle<T>);

impl<T: Send + 'static> AbortOnDrop<T> {
    /// Spawn `future` on the current runtime, tied to the returned guard.
    pub fn spawn(future: impl Future<Output = T> + Send + 'static) -> Self {
        Self(tokio::spawn(future))
    }
}

impl<T> AbortOnDrop<T> {
    /// Stop the task now.
    pub fn abort(&self) {
        self.0.abort();
    }

    pub fn is_finished(&self) -> bool {
        self.0.is_finished()
    }
}

impl<T> From<JoinHandle<T>> for AbortOnDrop<T> {
    fn from(handle: JoinHandle<T>) -> Self {
        Self(handle)
    }
}

impl<T> Drop for AbortOnDrop<T> {
    fn drop(&mut self) {
        self.0.abort();
    }
}

impl<T> Future for AbortOnDrop<T> {
    type Output = Result<T, JoinError>;

    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        Pin::new(&mut self.0).poll(cx)
    }
}

/// A call's tasks: all aborted together when the set is dropped.
#[derive(Debug, Default)]
pub struct TaskSet(Vec<AbortOnDrop<()>>);

impl TaskSet {
    pub fn new() -> Self {
        Self::default()
    }

    /// Spawn `future` as one of the set's tasks.
    pub fn spawn(&mut self, future: impl Future<Output = ()> + Send + 'static) {
        self.0.push(AbortOnDrop::spawn(future));
    }

    /// Take an already spawned task into the set.
    pub fn push(&mut self, handle: JoinHandle<()>) {
        self.0.push(handle.into());
    }

    /// Stop every task now.
    pub fn abort_all(&self) {
        for t in &self.0 {
            t.abort();
        }
    }

    pub fn len(&self) -> usize {
        self.0.len()
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}

#[cfg(test)]
#[cfg_attr(ost_coverage, coverage(off))]
mod tests {
    use super::*;
    use std::sync::Arc;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::time::Duration;

    /// Sets its flag when dropped (the task holding it was aborted or done).
    struct SetOnDrop(Arc<AtomicBool>);

    impl Drop for SetOnDrop {
        fn drop(&mut self) {
            self.0.store(true, Ordering::SeqCst);
        }
    }

    /// A task that never ends by itself, and the flag its end sets.
    fn watched() -> (impl Future<Output = ()> + Send + 'static, Arc<AtomicBool>) {
        let ended = Arc::new(AtomicBool::new(false));
        let guard = SetOnDrop(ended.clone());
        let fut = async move {
            let _guard = guard;
            std::future::pending::<()>().await;
        };
        (fut, ended)
    }

    async fn settle(flag: &AtomicBool) -> bool {
        for _ in 0..200 {
            if flag.load(Ordering::SeqCst) {
                return true;
            }
            tokio::time::sleep(Duration::from_millis(5)).await;
        }
        false
    }

    #[tokio::test]
    async fn dropping_the_guard_aborts_its_task() {
        let (fut, ended) = watched();
        let guard = AbortOnDrop::spawn(fut);
        tokio::task::yield_now().await;
        assert!(!ended.load(Ordering::SeqCst));
        drop(guard);
        assert!(settle(&ended).await, "the task outlived its guard");
    }

    #[tokio::test]
    async fn a_guard_awaits_like_its_join_handle() {
        let guard = AbortOnDrop::spawn(async { 7 });
        assert_eq!(guard.await.unwrap(), 7);
    }

    /// As a call's start does: tasks spawned, then a `?` returns early.
    async fn failing_start(
        a: impl Future<Output = ()> + Send + 'static,
        b: impl Future<Output = ()> + Send + 'static,
    ) -> anyhow::Result<TaskSet> {
        let mut tasks = TaskSet::new();
        tasks.spawn(a);
        tasks.spawn(b);
        tokio::task::yield_now().await;
        anyhow::bail!("ICE found no path")
    }

    #[tokio::test]
    async fn an_early_return_stops_every_task_of_the_set() {
        let (a, a_ended) = watched();
        let (b, b_ended) = watched();
        assert!(failing_start(a, b).await.is_err());
        assert!(settle(&a_ended).await && settle(&b_ended).await);
    }

    #[tokio::test]
    async fn a_set_counts_its_tasks_and_aborts_them_all() {
        let mut tasks = TaskSet::new();
        assert!(tasks.is_empty());
        let (a, a_ended) = watched();
        let (b, b_ended) = watched();
        tasks.spawn(a);
        tasks.push(tokio::spawn(b));
        assert_eq!(tasks.len(), 2);
        assert!(!tasks.is_empty());
        tokio::task::yield_now().await;
        tasks.abort_all();
        assert!(settle(&a_ended).await && settle(&b_ended).await);
        // Aborted, not dropped: the set still holds them.
        assert_eq!(tasks.len(), 2);
    }

    #[tokio::test]
    async fn a_guard_can_be_aborted_and_says_when_it_finished() {
        let done = AbortOnDrop::spawn(async {});
        for _ in 0..200 {
            if done.is_finished() {
                break;
            }
            tokio::task::yield_now().await;
        }
        assert!(done.is_finished());
        let (fut, ended) = watched();
        let guard: AbortOnDrop<()> = tokio::spawn(fut).into();
        assert!(!guard.is_finished());
        guard.abort();
        assert!(settle(&ended).await);
        assert!(guard.await.unwrap_err().is_cancelled());
    }
}
