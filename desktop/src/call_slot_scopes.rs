//! Lint (a test): no `call_slot()` lock scope in the desktop awaits the
//! network (review perf L4, TASK-0490).
//!
//! The call slot is one lock for every call. A holder that awaits a
//! request to the call service holds up everything else about the calls
//! (roster updates, re-offers, ends) for as long as the network takes, so
//! a call's requests are prepared under the lock and sent once it's let go
//! (`teams_cli::calling::call_request`). This reads `desktop/src/*.rs`,
//! finds each lock scope and fails on any `.await` in it but the local
//! ones in [`LOCAL`].
//!
//! A lock scope is, for `call_slot().lock().await`:
//! - bound to a name (`let mut slot = …;`, or assigned again): to the end
//!   of the block, but not after a `drop(name)` (to the end of the block
//!   the drop is in);
//! - in an `if`, `while` condition: that condition; in an `if let`,
//!   `while let` or `match` head: through its block;
//! - otherwise a temporary: to the end of its statement.
//!
//! Awaits inside a `spawn(async { … })` within a scope don't hold the
//! lock. It reads text, not types: a guard passed by value, or a function
//! awaited under the lock that itself awaits the network, is not seen
//! beyond the name of what's awaited.

/// What may be awaited while the slot is held: local work, never the
/// network (another lock, a media session's counters).
const LOCAL: &[&str] = &["lock", "stats", "audio_stats", "video_stats"];

const OPEN: &[char] = &['(', '[', '{'];
const CLOSE: &[char] = &[')', ']', '}'];

/// The source with comments, strings and char literals blanked (newlines
/// kept, so offsets and lines still match).
fn strip(src: &str) -> Vec<char> {
    let s: Vec<char> = src.chars().collect();
    let mut out = s.clone();
    let n = s.len();
    let blank = |out: &mut Vec<char>, a: usize, b: usize| {
        for c in out.iter_mut().take(b.min(n)).skip(a) {
            if *c != '\n' {
                *c = ' ';
            }
        }
    };
    let starts = |i: usize, p: &str| p.chars().enumerate().all(|(k, c)| s.get(i + k) == Some(&c));
    let ident = |c: char| c.is_alphanumeric() || c == '_';
    let mut i = 0;
    while i < n {
        let c = s[i];
        if starts(i, "//") {
            let mut j = i;
            while j < n && s[j] != '\n' {
                j += 1;
            }
            blank(&mut out, i, j);
            i = j;
        } else if starts(i, "/*") {
            let (mut depth, mut j) = (1, i + 2);
            while j < n && depth > 0 {
                if starts(j, "/*") {
                    depth += 1;
                    j += 2;
                } else if starts(j, "*/") {
                    depth -= 1;
                    j += 2;
                } else {
                    j += 1;
                }
            }
            blank(&mut out, i, j);
            i = j;
        } else if (c == 'r' || (c == 'b' && s.get(i + 1) == Some(&'r')))
            && (i == 0 || !ident(s[i - 1]))
            && {
                let k = if c == 'b' { i + 2 } else { i + 1 };
                let mut h = k;
                while s.get(h) == Some(&'#') {
                    h += 1;
                }
                s.get(h) == Some(&'"')
            }
        {
            // A raw string: r"…", r#"…"#, br"…".
            let mut k = if c == 'b' { i + 2 } else { i + 1 };
            let mut hashes = 0;
            while s[k] == '#' {
                hashes += 1;
                k += 1;
            }
            let mut j = k + 1;
            while j < n && !(s[j] == '"' && (0..hashes).all(|h| s.get(j + 1 + h) == Some(&'#'))) {
                j += 1;
            }
            blank(&mut out, k + 1, j);
            i = j + 1 + hashes;
        } else if c == '"' {
            let mut j = i + 1;
            while j < n && s[j] != '"' {
                j += if s[j] == '\\' { 2 } else { 1 };
            }
            blank(&mut out, i + 1, j);
            i = j + 1;
        } else if c == '\'' {
            // A char literal ('x', '\n', '\u{1F600}'), else a lifetime.
            if s.get(i + 1) == Some(&'\\') {
                let mut j = i + 3;
                while j < n && s[j] != '\'' {
                    j += 1;
                }
                blank(&mut out, i + 1, j);
                i = j + 1;
            } else if s.get(i + 2) == Some(&'\'') {
                blank(&mut out, i + 1, i + 2);
                i += 3;
            } else {
                i += 1;
            }
        } else {
            i += 1;
        }
    }
    out
}

/// Text at `i` matches `p`, skipping whitespace in the text where `p` has
/// a space. Returns where the match ends.
fn matches_at(s: &[char], i: usize, p: &str) -> Option<usize> {
    let mut j = i;
    for pc in p.chars() {
        if pc == ' ' {
            while j < s.len() && s[j].is_whitespace() {
                j += 1;
            }
        } else if s.get(j) == Some(&pc) {
            j += 1;
        } else {
            return None;
        }
    }
    Some(j)
}

fn ident_char(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

/// Where the statement holding `pos` starts.
fn stmt_start(s: &[char], pos: usize) -> usize {
    let mut depth = 0usize;
    let mut i = pos;
    while i > 0 {
        let c = s[i - 1];
        if CLOSE.contains(&c) {
            if c == '}' && depth == 0 {
                return i;
            }
            depth += 1;
        } else if OPEN.contains(&c) {
            if depth == 0 {
                return i;
            }
            depth -= 1;
        } else if c == ';' && depth == 0 {
            return i;
        }
        i -= 1;
    }
    0
}

/// The next non-space text after `i` starts with `p`.
fn next_is(s: &[char], i: usize, p: &str) -> bool {
    let mut j = i;
    while j < s.len() && s[j].is_whitespace() {
        j += 1;
    }
    matches_at(s, j, p).is_some()
}

/// Where the statement holding `pos` ends.
fn stmt_end(s: &[char], pos: usize, is_let: bool) -> usize {
    let mut depth = 0i64;
    for (i, &c) in s.iter().enumerate().skip(pos) {
        if OPEN.contains(&c) {
            depth += 1;
        } else if CLOSE.contains(&c) {
            depth -= 1;
            if depth < 0 {
                return i;
            }
            if depth == 0
                && c == '}'
                && !is_let
                && !next_is(s, i + 1, "else")
                && !next_is(s, i + 1, ".")
                && !next_is(s, i + 1, "?")
            {
                return i + 1;
            }
        } else if c == ';' && depth == 0 {
            return i + 1;
        }
    }
    s.len()
}

/// The end of the block holding `pos` (its closing brace).
fn block_end(s: &[char], pos: usize) -> usize {
    let mut depth = 0i64;
    for (i, &c) in s.iter().enumerate().skip(pos) {
        if OPEN.contains(&c) {
            depth += 1;
        } else if CLOSE.contains(&c) {
            depth -= 1;
            if depth < 0 {
                return i;
            }
        }
    }
    s.len()
}

/// The first `{` at this depth from `pos` (an `if`'s or `match`'s block).
fn open_brace(s: &[char], pos: usize) -> usize {
    let mut depth = 0i64;
    for (i, &c) in s.iter().enumerate().skip(pos) {
        if c == '{' && depth == 0 {
            return i;
        }
        if OPEN.contains(&c) {
            depth += 1;
        } else if CLOSE.contains(&c) {
            depth -= 1;
        }
    }
    s.len()
}

/// The keyword (`if`, `while`, `match`, and whether `let` follows) whose
/// head holds `pos`, between the statement's start and `pos`.
fn head_keyword(s: &[char], start: usize, pos: usize) -> Option<(&'static str, bool)> {
    let mut found = None;
    let mut i = start;
    while i < pos {
        if (i == 0 || !ident_char(s[i - 1]))
            && let Some(kw) = ["if", "while", "match"]
                .into_iter()
                .find(|k| matches_at(s, i, k).is_some_and(|e| e < s.len() && !ident_char(s[e])))
        {
            let after = i + kw.len();
            // Its head reaches `pos`: no group closes, and no block opens,
            // between them.
            let mut bal = 0i64;
            let clean = s[after..pos].iter().all(|&c| {
                if c == '{' {
                    return false;
                }
                if OPEN.contains(&c) {
                    bal += 1;
                } else if CLOSE.contains(&c) {
                    bal -= 1;
                }
                bal >= 0
            });
            if clean {
                let with_let =
                    matches_at(s, after, " let").is_some_and(|e| e < s.len() && !ident_char(s[e]));
                found = Some((kw, with_let));
            }
        }
        i += 1;
    }
    found
}

/// The lock scopes in `s`: (where the lock is taken, the ranges it is
/// held over).
fn lock_scopes(s: &[char]) -> Vec<(usize, Vec<(usize, usize)>)> {
    const LOCK: &str = "call_slot() . lock() . await";
    let mut scopes = Vec::new();
    for at in 0..s.len() {
        if at > 0 && ident_char(s[at - 1]) {
            continue;
        }
        let Some(end) = matches_at(s, at, LOCK) else {
            continue;
        };
        let start = stmt_start(s, at);
        if let Some((kw, with_let)) = head_keyword(s, start, at) {
            let brace = open_brace(s, end);
            let to = if (kw == "if" || kw == "while") && !with_let {
                brace
            } else {
                block_end(s, brace + 1) + 1
            };
            scopes.push((at, vec![(end, to)]));
            continue;
        }
        let head: String = s[start..at].iter().collect();
        let head = head.trim();
        let is_let = head.starts_with("let ");
        let stmt = stmt_end(s, end, is_let);
        // Bound to a name: `let [mut] name =` or `name =`, the statement
        // ending right after the lock.
        let name = head
            .strip_prefix("let ")
            .map(|h| h.trim_start().strip_prefix("mut ").unwrap_or(h).trim())
            .unwrap_or(head)
            .strip_suffix('=')
            .map(str::trim)
            .filter(|n| !n.is_empty() && n.chars().all(ident_char));
        let bound = name.is_some() && next_is(s, end, ";");
        let Some(name) = name.filter(|_| bound) else {
            scopes.push((at, vec![(end, stmt)]));
            continue;
        };
        // To the end of the block, less what follows each drop of it
        // (to the end of the block the drop is in).
        let scope_end = block_end(s, stmt);
        let drop_call = format!("drop ( {name} )");
        let mut held = vec![(stmt, scope_end)];
        let mut i = stmt;
        while i < scope_end {
            if !ident_char(s[i - 1])
                && let Some(e) = matches_at(s, i, &drop_call)
            {
                let gap = (i, block_end(s, e).min(scope_end));
                held = held
                    .into_iter()
                    .flat_map(|(a, b)| {
                        let mut parts = Vec::new();
                        if a < gap.0.min(b) {
                            parts.push((a, gap.0.min(b)));
                        }
                        if gap.1.max(a) < b {
                            parts.push((gap.1.max(a), b));
                        }
                        parts
                    })
                    .collect();
                i = e;
            } else {
                i += 1;
            }
        }
        scopes.push((at, held));
    }
    scopes
}

/// What the `.await` at `at` awaits: the name of the method or function
/// called just before it.
fn awaited(s: &[char], at: usize) -> String {
    let mut i = at;
    while i > 0 && s[i - 1].is_whitespace() {
        i -= 1;
    }
    if i > 0 && s[i - 1] == '?' {
        i -= 1;
    }
    if i > 0 && s[i - 1] == ')' {
        let mut depth = 0;
        while i > 0 {
            i -= 1;
            if CLOSE.contains(&s[i]) {
                depth += 1;
            } else if OPEN.contains(&s[i]) {
                depth -= 1;
                if depth == 0 {
                    break;
                }
            }
        }
        while i > 0 && s[i - 1].is_whitespace() {
            i -= 1;
        }
    }
    let end = i;
    while i > 0 && (ident_char(s[i - 1]) || s[i - 1] == ':') {
        i -= 1;
    }
    s[i..end]
        .iter()
        .collect::<String>()
        .rsplit("::")
        .next()
        .unwrap_or_default()
        .to_string()
}

/// Each `.await` held under a lock scope in `src` but the local ones:
/// (line of the await, line of the lock, what it awaits).
fn findings(src: &str) -> Vec<(usize, usize, String)> {
    let s = strip(src);
    let line = |pos: usize| s[..pos].iter().filter(|&&c| c == '\n').count() + 1;
    // Spawned work runs on its own, not under the lock.
    let mut spawned = Vec::new();
    for i in 0..s.len() {
        if (i == 0 || !ident_char(s[i - 1]))
            && let Some(e) = matches_at(&s, i, "spawn ( async ")
        {
            let body = matches_at(&s, e, "move ").unwrap_or(e);
            if s.get(body) == Some(&'{') {
                spawned.push((body, block_end(&s, body + 1)));
            }
        }
    }
    let mut out = Vec::new();
    for (lock, ranges) in lock_scopes(&s) {
        for (from, to) in ranges {
            for i in from..to.min(s.len()) {
                let Some(e) = matches_at(&s, i, ".await") else {
                    continue;
                };
                if e < s.len() && ident_char(s[e]) {
                    continue;
                }
                if spawned.iter().any(|&(a, b)| lock < a && a <= i && i < b) {
                    continue;
                }
                let what = awaited(&s, i);
                if LOCAL.contains(&what.as_str()) {
                    continue;
                }
                out.push((line(i), line(lock), what));
            }
        }
    }
    out.sort();
    out.dedup();
    out
}

#[test]
fn no_call_slot_scope_awaits_the_network() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut files: Vec<_> = std::fs::read_dir(&dir)
        .expect("desktop/src")
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.extension().is_some_and(|x| x == "rs"))
        .collect();
    files.sort();
    let mut bad = Vec::new();
    let mut locks = 0;
    for f in &files {
        let src = std::fs::read_to_string(f).expect("source");
        locks += lock_scopes(&strip(&src)).len();
        for (at, lock, what) in findings(&src) {
            let name = f.file_name().unwrap_or_default().to_string_lossy();
            bad.push(format!(
                "{name}:{at}: awaits `{what}` under the call slot locked at line {lock}"
            ));
        }
    }
    // The scan sees the lock scopes (a renamed lock would hide them all).
    assert!(locks > 100, "only {locks} call_slot() lock scopes found");
    assert!(
        bad.is_empty(),
        "awaits under call_slot() (prepare the request under the lock, send it after; \
         TASK-0490):\n{}",
        bad.join("\n")
    );
}

#[test]
fn the_scan_finds_awaits_under_the_lock() {
    let src = r#"
async fn a() {
    let mut slot = call_slot().lock().await;
    slot.outgoing.as_ref().unwrap().lobby().await; // held
    drop(slot);
    send().await; // let go
}
async fn b() {
    let r = match call_slot().lock().await.outgoing.as_ref() {
        Some(c) => c.park().await, // held through the match
        None => Ok(()),
    };
    if call_slot().lock().await.outgoing.is_none() {
        CallAuth::load().await; // an if condition's temporary is gone
    }
    if let Some(c) = call_slot().lock().await.outgoing.as_ref() {
        c.admit("x").await; // held through an if let's block
    }
    let x = call_slot().lock().await.outgoing.as_ref().map(|c| c.lobby_request());
    x.await; // a let's temporary is gone at its `;`
}
async fn c() {
    let mut slot = call_slot().lock().await;
    loop {
        if done(&slot) {
            break;
        }
        drop(slot);
        tokio::time::sleep(d).await; // let go in the loop
        slot = call_slot().lock().await;
    }
    slot.update("{ '}' \" }").await; // held again after it
    other().lock().await; // local
    runtime().spawn(async move {
        hold().await; // spawned
    });
    // comment().await
}
"#;
    let found: Vec<(usize, String)> = findings(src)
        .into_iter()
        .map(|(line, _, what)| (line, what))
        .collect();
    assert_eq!(
        found,
        vec![
            (4, "lobby".to_string()),
            (10, "park".to_string()),
            (17, "admit".to_string()),
            (32, "update".to_string()),
        ]
    );
}

#[cfg(test)]
#[path = "call_slot_scopes_strip_tests.rs"]
mod strip_tests;
