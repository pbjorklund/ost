//! Which calls are this device's (other_device.rs), apart from the
//! CallBackend QObject's invokables, so it's measured and unit-tested:
//! the other-device banner and Join's "on another device" check leave
//! these out.

use super::*;

/// This device's calls' ids: one we placed or joined, one we answered (a
/// 1:1 call has no thread to tell it by) and the main meeting held while
/// we're in one of its breakout rooms.
pub(super) fn own_call_ids(calls: &CallIds) -> Vec<String> {
    [
        calls.placed.as_ref().map(|(id, _, _, _)| id.clone()),
        calls.answered.clone(),
        calls.held_main.clone(),
    ]
    .into_iter()
    .flatten()
    // (the calls held for waiting ones are this device's too)
    .chain(calls.held_waiting.iter().cloned())
    .filter(|s| !s.is_empty())
    .collect()
}

/// The chat of the call we're in (`thread`, read only while in one).
pub(super) fn own_threads(in_call: bool, thread: impl FnOnce() -> String) -> Vec<String> {
    let own = if in_call { thread() } else { String::new() };
    [own].into_iter().filter(|s| !s.is_empty()).collect()
}

#[cfg(test)]
#[cfg_attr(ost_coverage, coverage(off))]
mod tests {
    use super::*;

    #[test]
    fn this_devices_calls_are_the_ones_it_placed_answered_or_holds() {
        assert!(own_call_ids(&CallIds::default()).is_empty());
        let calls = CallIds {
            placed: Some(("placed".into(), "19:t".into(), "p".into(), "e".into())),
            answered: Some("answered".into()),
            held_main: Some("main".into()),
            ..Default::default()
        };
        assert_eq!(own_call_ids(&calls), vec!["placed", "answered", "main"]);
        let waiting = CallIds {
            answered: Some("second".into()),
            held_waiting: vec!["held".into(), "older".into()],
            ..Default::default()
        };
        assert_eq!(own_call_ids(&waiting), vec!["second", "held", "older"]);
        // Empty ids (not known yet) aren't calls.
        let unknown = CallIds {
            placed: Some((String::new(), "19:t".into(), String::new(), String::new())),
            answered: Some(String::new()),
            ..Default::default()
        };
        assert!(own_call_ids(&unknown).is_empty());
    }

    #[test]
    fn the_chat_counts_only_while_in_a_call() {
        assert_eq!(
            own_threads(true, || "19:chat@thread.v2".into()),
            vec!["19:chat@thread.v2"]
        );
        assert!(own_threads(true, String::new).is_empty());
        let mut asked = false;
        assert!(
            own_threads(false, || {
                asked = true;
                "19:chat@thread.v2".into()
            })
            .is_empty()
        );
        assert!(!asked, "the thread isn't read outside a call");
    }
}
