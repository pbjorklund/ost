//! Each conversation's last timeline, kept on disk so a chat, channel or
//! post thread opened for the first time since start shows its messages at
//! once while they load again, as Teams shows the messages it keeps in its
//! own store (TASK-0493 to TASK-0495). The service's answer replaces them a
//! moment later.
//!
//! The files are the account's own (one folder per profile, owner-only,
//! written atomically) and go with a sign-out or a removed profile. A file
//! names its conversation and owner inside, so a name collision or another
//! account's file is never shown; a file from another OST build (another
//! format or sanitizer) is ignored.

use std::path::{Path, PathBuf};

use teams_cli::api::messages::MessageView;

/// The newest messages kept per conversation: more than a window shows,
/// so the view looks the same until the fresh page lands.
pub const KEEP_MESSAGES: usize = 100;
/// Conversations kept; the least recently saved go first.
const KEEP_FILES: usize = 64;
/// Bump when what a file holds changes meaning.
const FORMAT: u32 = 1;

#[derive(serde::Serialize, serde::Deserialize)]
struct Stored {
    format: u32,
    /// The OST build that wrote it (`build_tag`): its HTML went through
    /// that build's sanitizer, so another build doesn't show it.
    version: String,
    /// The account's MRI (lower case).
    owner: String,
    /// The conversation ("<chat id>", or "<channel>;messageid=<post>").
    key: String,
    messages: Vec<MessageView>,
}

/// This build of OST: its version and its executable's size and time, so
/// a file written by another build (another sanitizer) is never shown.
fn build_tag() -> &'static str {
    static TAG: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    TAG.get_or_init(|| {
        let exe = std::env::current_exe()
            .and_then(std::fs::metadata)
            .ok()
            .map(|m| {
                let t = m
                    .modified()
                    .ok()
                    .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
                    .map_or(0, |d| d.as_nanos());
                format!("{}-{t}", m.len())
            })
            .unwrap_or_default();
        format!("{}-{exe}", env!("CARGO_PKG_VERSION"))
    })
}

/// This profile's folder: `$XDG_CACHE_HOME/ost/timelines[-<profile>]`.
fn dir() -> Option<PathBuf> {
    let base = teams_cli::api::disk_cache::base()?;
    Some(match teams_cli::config::profile() {
        Some(p) => base.join(format!("timelines-{p}")),
        None => base.join("timelines"),
    })
}

/// A conversation's file name: FNV-1a of its key (the key itself is
/// checked inside).
fn file_name(key: &str) -> String {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in key.bytes() {
        h ^= u64::from(b);
        h = h.wrapping_mul(0x0100_0000_01b3);
    }
    format!("{h:016x}.json")
}

/// What is kept of `key`'s timeline: its newest `KEEP_MESSAGES` messages,
/// a post thread's post among them even when it is older (the thread's
/// view is drawn from its post).
pub fn kept_part(key: &str, timeline: &[MessageView]) -> Vec<MessageView> {
    let mut from = timeline.len().saturating_sub(KEEP_MESSAGES);
    let mut out = Vec::new();
    if let Some((_, root)) = key.split_once(";messageid=")
        && let Some(post) = timeline[..from].iter().find(|m| m.id == root)
    {
        out.push(post.clone());
        from += 1;
    }
    out.extend_from_slice(&timeline[from..]);
    out
}

/// The stored form of a timeline: what is kept of it (`kept_part`),
/// without what only held for the visit that loaded them (the "Last read"
/// line, Undo).
fn stored(key: &str, owner: &str, timeline: &[MessageView]) -> Stored {
    let messages = kept_part(key, timeline)
        .into_iter()
        .map(|mut m| {
            m.first_unread = false;
            m.undoable = false;
            m
        })
        .collect();
    Stored {
        format: FORMAT,
        version: build_tag().to_string(),
        owner: owner.to_ascii_lowercase(),
        key: key.to_string(),
        messages,
    }
}

fn parse(bytes: &[u8], key: &str, owner: &str) -> Option<Vec<MessageView>> {
    let s: Stored = serde_json::from_slice(bytes).ok()?;
    (s.format == FORMAT
        && s.version == build_tag()
        && !owner.is_empty()
        && s.owner == owner.to_ascii_lowercase()
        && s.key == key
        && !s.messages.is_empty())
    .then_some(s.messages)
}

/// The writes and the clears, one at a time, with the number of clears so
/// far: a write decided before a clear (a sign-out) never lands after it.
static GENERATION: std::sync::Mutex<u64> = std::sync::Mutex::new(0);

/// The timelines' generation now (taken when a load starts).
pub fn generation() -> u64 {
    *GENERATION.lock().unwrap_or_else(|e| e.into_inner())
}

/// Keep `timeline` as `key`'s last one (off the GUI thread: it writes),
/// unless the timelines were cleared since `generation`. An empty one
/// (history removed, its last message deleted) forgets the kept one.
pub fn save(generation: u64, key: &str, owner: &str, timeline: &[MessageView]) {
    if owner.is_empty() {
        return;
    }
    let Some(dir) = dir() else { return };
    save_at(&dir, generation, key, owner, timeline);
}

fn save_at(dir: &Path, generation: u64, key: &str, owner: &str, timeline: &[MessageView]) {
    let g = GENERATION.lock().unwrap_or_else(|e| e.into_inner());
    if *g != generation {
        return;
    }
    save_in(dir, key, owner, timeline);
}

fn save_in(dir: &Path, key: &str, owner: &str, timeline: &[MessageView]) {
    if timeline.is_empty() {
        let _ = std::fs::remove_file(dir.join(file_name(key)));
        return;
    }
    let Ok(bytes) = serde_json::to_vec(&stored(key, owner, timeline)) else {
        return;
    };
    if let Err(e) = teams_cli::private_fs::write_private(&dir.join(file_name(key)), &bytes) {
        tracing::debug!("timeline not kept: {e}");
        return;
    }
    trim(dir, KEEP_FILES);
}

/// `key`'s last timeline, if this account kept one.
pub fn load(key: &str, owner: &str) -> Option<Vec<MessageView>> {
    load_in(&dir()?, key, owner)
}

fn load_in(dir: &Path, key: &str, owner: &str) -> Option<Vec<MessageView>> {
    let bytes = std::fs::read(dir.join(file_name(key))).ok()?;
    parse(&bytes, key, owner)
}

/// Forget every timeline of this profile (sign-out, profile removed).
pub fn clear() {
    let mut g = GENERATION.lock().unwrap_or_else(|e| e.into_inner());
    *g += 1;
    if let Some(dir) = dir() {
        match std::fs::remove_dir_all(&dir) {
            Ok(()) => {}
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            Err(e) => tracing::warn!("couldn't remove {}: {e}", dir.display()),
        }
    }
}

/// Keep the `keep` most recently written files.
fn trim(dir: &Path, keep: usize) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    let mut files: Vec<(std::time::SystemTime, PathBuf)> = entries
        .flatten()
        .filter(|e| e.file_name().to_str().is_some_and(|n| n.ends_with(".json")))
        .filter_map(|e| Some((e.metadata().ok()?.modified().ok()?, e.path())))
        .collect();
    if files.len() <= keep {
        return;
    }
    files.sort_by(|a, b| b.0.cmp(&a.0));
    for (_, path) in files.into_iter().skip(keep) {
        let _ = std::fs::remove_file(path);
    }
}

#[cfg(test)]
#[cfg_attr(ost_coverage, coverage(off))]
mod tests {
    use super::*;

    fn msg(id: &str) -> MessageView {
        MessageView {
            id: id.into(),
            kind: "message".into(),
            html: format!("<p>{id}</p>"),
            first_unread: id == "2",
            undoable: true,
            ..Default::default()
        }
    }

    fn tmp() -> PathBuf {
        let d = std::env::temp_dir().join(format!(
            "ost-timeline-cache-{}",
            uuid::Uuid::new_v4().simple()
        ));
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn round_trip_keeps_the_newest_without_visit_marks() {
        let d = tmp();
        let timeline: Vec<_> = (0..150).map(|i| msg(&i.to_string())).collect();
        save_in(&d, "19:a@thread.v2", "8:orgid:me", &timeline);
        let back = load_in(&d, "19:a@thread.v2", "8:orgid:me").unwrap();
        assert_eq!(back.len(), KEEP_MESSAGES);
        assert_eq!(back.first().unwrap().id, "50");
        assert_eq!(back.last().unwrap().id, "149");
        assert_eq!(back.last().unwrap().html, "<p>149</p>");
        assert!(back.iter().all(|m| !m.first_unread && !m.undoable));
        std::fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn another_owner_or_conversation_sees_nothing() {
        let d = tmp();
        save_in(&d, "19:a@thread.v2", "8:orgid:me", &[msg("1")]);
        assert!(load_in(&d, "19:a@thread.v2", "8:orgid:other").is_none());
        assert!(load_in(&d, "19:a@thread.v2", "").is_none());
        assert!(load_in(&d, "19:b@thread.v2", "8:orgid:me").is_none());
        // A file under the right name that names another conversation
        // (a collision) isn't shown either.
        std::fs::copy(
            d.join(file_name("19:a@thread.v2")),
            d.join(file_name("19:b@thread.v2")),
        )
        .unwrap();
        assert!(load_in(&d, "19:b@thread.v2", "8:orgid:me").is_none());
        std::fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn a_write_decided_before_a_clear_is_dropped() {
        let d = tmp();
        let before = generation();
        // (A clear: the generation moves on.)
        *GENERATION.lock().unwrap() += 1;
        save_at(&d, before, "k", "me", &[msg("1")]);
        assert!(load_in(&d, "k", "me").is_none());
        save_at(&d, generation(), "k", "me", &[msg("1")]);
        assert!(load_in(&d, "k", "me").is_some());
        std::fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn a_long_threads_post_is_kept_with_its_newest_replies() {
        let key = "19:c@thread.tacv2;messageid=0";
        let thread: Vec<_> = (0..150).map(|i| msg(&i.to_string())).collect();
        let kept = kept_part(key, &thread);
        assert_eq!(kept.len(), KEEP_MESSAGES);
        assert_eq!(kept[0].id, "0");
        assert_eq!(kept[1].id, "51");
        assert_eq!(kept.last().unwrap().id, "149");
        // Kept again (the write after keep_on_disk's): the same.
        let again = kept_part(key, &kept);
        assert_eq!(
            again.iter().map(|m| &m.id).collect::<Vec<_>>(),
            kept.iter().map(|m| &m.id).collect::<Vec<_>>()
        );
        // A chat keeps only its newest.
        assert_eq!(kept_part("19:a@thread.v2", &thread)[0].id, "50");
    }

    #[test]
    fn an_empty_timeline_forgets_the_kept_one() {
        let d = tmp();
        save_in(&d, "k", "me", &[msg("1")]);
        save_in(&d, "k", "me", &[]);
        assert!(load_in(&d, "k", "me").is_none());
        assert!(!d.join(file_name("k")).exists());
        std::fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn another_version_or_format_is_ignored() {
        let mut s = stored("k", "me", &[msg("1")]);
        s.version = "0.0.1".into();
        assert!(parse(&serde_json::to_vec(&s).unwrap(), "k", "me").is_none());
        let mut s = stored("k", "me", &[msg("1")]);
        s.format = FORMAT + 1;
        assert!(parse(&serde_json::to_vec(&s).unwrap(), "k", "me").is_none());
        assert!(parse(b"not json", "k", "me").is_none());
    }

    #[test]
    fn trim_keeps_the_most_recent_files() {
        let d = tmp();
        for i in 0..5 {
            save_in(&d, &format!("k{i}"), "me", &[msg("1")]);
            // (Distinct modification times.)
            let t = std::time::SystemTime::UNIX_EPOCH + std::time::Duration::from_secs(1000 + i);
            std::fs::File::options()
                .write(true)
                .open(d.join(file_name(&format!("k{i}"))))
                .unwrap()
                .set_modified(t)
                .unwrap();
        }
        trim(&d, 2);
        let left: Vec<_> = (0..5)
            .filter(|i| d.join(file_name(&format!("k{i}"))).exists())
            .collect();
        assert_eq!(left, vec![3, 4]);
        std::fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    #[cfg(unix)]
    fn files_are_owner_only() {
        use std::os::unix::fs::PermissionsExt;
        let d = tmp().join("sub");
        save_in(&d, "k", "me", &[msg("1")]);
        let mode = std::fs::metadata(d.join(file_name("k")))
            .unwrap()
            .permissions()
            .mode();
        assert_eq!(mode & 0o777, 0o600);
        std::fs::remove_dir_all(d.parent().unwrap()).unwrap();
    }
}
