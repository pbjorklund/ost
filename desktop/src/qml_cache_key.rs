//! The QML disk cache's key: a hash of the shipped QML and JavaScript
//! sources (TASK-0766). Shared by build.rs, which compiles it in as
//! `OST_QML_SOURCES_KEY`, and the desktop app's tests, which recompute it.
//!
//! Qt names a unit it compiles at run time by the file's qrc path and
//! checks it only by the resource's time stamp (Qt 6.10 and 6.12,
//! `CompilationUnit::verifyHeader`), so two builds whose resources carry
//! the same stamp would run each other's compiled code. OST keeps the cache
//! in a folder named by this key instead, so a build only reads what its
//! own sources compiled to.

/// The sources under `dir` that end up in the binary: `.qml`, `.mjs` and
/// `.js` files, by their path relative to `dir`, sorted.
pub fn sources(dir: &std::path::Path) -> std::io::Result<Vec<(String, Vec<u8>)>> {
    fn walk(
        root: &std::path::Path,
        dir: &std::path::Path,
        out: &mut Vec<(String, Vec<u8>)>,
    ) -> std::io::Result<()> {
        for entry in std::fs::read_dir(dir)? {
            let path = entry?.path();
            if path.is_dir() {
                walk(root, &path, out)?;
            } else if matches!(
                path.extension().and_then(|e| e.to_str()),
                Some("qml" | "mjs" | "js")
            ) {
                let rel = path
                    .strip_prefix(root)
                    .unwrap_or(&path)
                    .to_string_lossy()
                    .replace('\\', "/");
                out.push((rel, std::fs::read(&path)?));
            }
        }
        Ok(())
    }
    let mut out = Vec::new();
    walk(dir, dir, &mut out)?;
    out.sort_by(|a, b| a.0.cmp(&b.0));
    Ok(out)
}

/// The key of `files` (path and contents): FNV-1a, 64 bits, over each
/// path and content with their lengths, as 16 hex digits. Stable across
/// Rust versions and machines, so reproducible builds agree on it.
pub fn key(files: &[(String, Vec<u8>)]) -> String {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    let mut feed = |bytes: &[u8]| {
        for b in (bytes.len() as u64).to_le_bytes().iter().chain(bytes) {
            h ^= u64::from(*b);
            h = h.wrapping_mul(0x0000_0100_0000_01b3);
        }
    };
    for (path, content) in files {
        feed(path.as_bytes());
        feed(content);
    }
    format!("{h:016x}")
}
