//! Whom the minute presence poll keeps up to date: the 1:1 chats' people,
//! you, and the people views asked about lately (`load_presences`:
//! channel posts' authors, people cards), the most recently asked first.

use std::collections::{HashMap, HashSet};

/// The people views asked about, by when they last asked (a counter, so
/// the order is exact), keyed by lowercase MRI with the MRI as asked.
#[derive(Default)]
pub(crate) struct PresenceWatch {
    asked: HashMap<String, (u64, String)>,
    tick: u64,
}

impl PresenceWatch {
    /// Note that a view asked about these people just now. Only work
    /// users (`8:orgid:`) are watched; the list never holds more than
    /// twice `keep` (the oldest go).
    pub(crate) fn touch<'a>(&mut self, mris: impl IntoIterator<Item = &'a str>, keep: usize) {
        for m in mris {
            let key = m.to_ascii_lowercase();
            if !key.starts_with("8:orgid:") {
                continue;
            }
            self.tick += 1;
            self.asked.insert(key, (self.tick, m.to_string()));
        }
        if self.asked.len() > keep.saturating_mul(2) {
            let newest: HashSet<String> = self.newest(keep).into_iter().collect();
            self.asked.retain(|k, _| newest.contains(k));
        }
    }

    /// The lowercase keys of the `n` most recently asked-about people.
    fn newest(&self, n: usize) -> Vec<String> {
        let mut all: Vec<(&String, u64)> = self.asked.iter().map(|(k, (t, _))| (k, *t)).collect();
        all.sort_unstable_by_key(|&(_, t)| std::cmp::Reverse(t));
        all.into_iter().take(n).map(|(k, _)| k.clone()).collect()
    }

    /// The `n` most recently asked-about people (as asked), newest first.
    pub(crate) fn recent(&self, n: usize) -> Vec<String> {
        self.newest(n)
            .into_iter()
            .filter_map(|k| self.asked.get(&k).map(|(_, m)| m.clone()))
            .collect()
    }
}

/// The people one poll asks about: each once whatever its case, in the
/// order given (chat partners, you, then the watched people).
pub(crate) fn poll_list(groups: impl IntoIterator<Item = String>) -> Vec<String> {
    let mut seen = HashSet::new();
    groups
        .into_iter()
        .filter(|m| seen.insert(m.to_ascii_lowercase()))
        .collect()
}

#[cfg(test)]
#[cfg_attr(ost_coverage, coverage(off))]
mod tests {
    use super::*;

    #[test]
    fn keeps_the_most_recently_asked_not_the_first_in_name_order() {
        let mut w = PresenceWatch::default();
        // 400 people asked about in turn, "zz" ones first, "aa" ones last:
        // the alphabetically first are the most recent and must be kept.
        let names: Vec<String> = (0..400)
            .map(|i| format!("8:orgid:{}{i:03}", if i < 200 { "zz" } else { "aa" }))
            .collect();
        w.touch(names.iter().map(String::as_str), 300);
        let kept = w.recent(300);
        assert_eq!(kept.len(), 300);
        assert_eq!(kept[0], "8:orgid:aa399");
        assert!(kept.contains(&"8:orgid:aa200".to_string()));
        assert!(kept.contains(&"8:orgid:zz100".to_string()));
        assert!(!kept.contains(&"8:orgid:zz099".to_string()));
        // Asked again: first again.
        w.touch(["8:orgid:ZZ000"], 300);
        assert_eq!(w.recent(1), vec!["8:orgid:ZZ000".to_string()]);
    }

    #[test]
    fn watches_work_users_only_and_stays_bounded() {
        let mut w = PresenceWatch::default();
        w.touch(["28:bot", "8:live:someone", "8:orgid:aa"], 3);
        assert_eq!(w.recent(10), vec!["8:orgid:aa".to_string()]);
        let many: Vec<String> = (0..50).map(|i| format!("8:orgid:p{i}")).collect();
        w.touch(many.iter().map(String::as_str), 3);
        assert!(w.asked.len() <= 6);
        assert_eq!(w.recent(1), vec!["8:orgid:p49".to_string()]);
    }

    #[test]
    fn a_poll_asks_about_each_person_once_in_any_case() {
        let list = poll_list(
            [
                "8:orgid:AA",
                "8:orgid:bb",
                "8:orgid:aa",
                "8:orgid:cc",
                "8:orgid:BB",
            ]
            .map(String::from),
        );
        assert_eq!(list, ["8:orgid:AA", "8:orgid:bb", "8:orgid:cc"]);
    }
}
