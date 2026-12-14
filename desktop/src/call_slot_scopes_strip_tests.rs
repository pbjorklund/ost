//! The lint's reading of Rust text: nested block comments, raw and byte
//! raw strings with hashes, char literals and lifetimes hide nothing that
//! follows them, and what's awaited is named through `?` and paths.

use super::*;

#[test]
fn comments_strings_and_chars_hide_only_themselves() {
    let src = r##"
async fn d<'a>(x: &'a str) {
    let mut slot = call_slot().lock().await;
    /* outer /* inner */ still a comment: hidden().await */
    let r = r#"raw "quoted" hidden().await"#;
    let b = br"bytes hidden().await";
    let c = '\'';
    let e = '\u{1F600}';
    let q = '"';
    slot.calls::service::ring(x)?.await; // held, named through ? and a path
    let s = "esc \" hidden().await";
    slot.park().await?;
}
"##;
    let found: Vec<(usize, String)> = findings(src)
        .into_iter()
        .map(|(line, _, what)| (line, what))
        .collect();
    assert_eq!(
        found,
        vec![(10, "ring".to_string()), (12, "park".to_string())]
    );
    // What's stripped keeps its length and its lines.
    let s = strip(src);
    assert_eq!(s.len(), src.chars().count());
    assert_eq!(
        s.iter().filter(|&&c| c == '\n').count(),
        src.matches('\n').count()
    );
}
