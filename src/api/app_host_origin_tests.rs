//! Which origins and stage addresses an app's frame may use, for the
//! shapes the other tests don't send: a password without a user name,
//! malformed valid-domain entries, and stage addresses that aren't plain
//! https URLs on a named host.

use super::*;

#[test]
fn an_origin_with_only_a_password_isnt_the_apps() {
    let domains = vec!["app.example.com".to_string()];
    assert!(origin_valid_for_app("https://app.example.com", &domains));
    assert!(!origin_valid_for_app(
        "https://:secret@app.example.com",
        &domains
    ));
}

#[test]
fn valid_domains_teams_wouldnt_accept_match_nothing() {
    for d in ["", "app.example.com/path", "app.example.*"] {
        assert!(
            !origin_valid_for_app("https://app.example.com", &[d.to_string()]),
            "{d:?}"
        );
    }
    // A wildcard label stands for one label only.
    let wild = vec!["*.example.com".to_string()];
    assert!(origin_valid_for_app("https://a.example.com/x", &wild));
    assert!(!origin_valid_for_app("https://a.b.example.com", &wild));
}

#[test]
fn the_stage_frames_only_plain_https_on_a_named_host() {
    for (kind, url) in [
        // Not a URL at all.
        ("whiteboard", "whiteboard"),
        // An address instead of a host name.
        ("whiteboard", "https://20.1.2.3/board"),
        ("extensible_app", "https://[2001:db8::1]/x"),
        // Spaces or control characters inside.
        ("whiteboard", "https://app.whiteboard.microsoft.com/a b"),
        ("whiteboard", "https://app.whiteboard.microsoft.com/\u{7}"),
        // A session kind the stage doesn't frame.
        ("poll", "https://app.whiteboard.microsoft.com/"),
    ] {
        assert!(!stage_frame_allowed(kind, url), "{kind} {url}");
    }
    // Spaces around it are only trimmed.
    assert!(stage_frame_allowed(
        "annotation",
        "  https://whiteboard.cloud.microsoft/me/whiteboards/1  "
    ));
    assert!(stage_frame_allowed(
        "extensible_app",
        "https://excel.officeapps.live.com/x/_layouts/xlviewerinternal.aspx"
    ));
}
