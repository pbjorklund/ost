//! A website tab's address: the host, port and path checks the other
//! tests don't reach.

use super::*;

#[test]
fn hosts_ports_and_paths_teams_turns_down() {
    for bad in [
        // A host starting with a dot or a hyphen.
        "https://.example.com",
        "https://-example.com/x",
        // An empty or non-numeric port, or one past 65535.
        "https://example.com:/x",
        "https://example.com:80a",
        "https://example.com:99999",
        // Characters a path can't hold as typed.
        "https://example.com/a|b",
        "https://example.com/{x}",
        "https://example.com/?q=\"x\"",
        "https://example.com/a\\b",
    ] {
        assert_eq!(
            website_url_error(bad).as_deref(),
            Some("That isn't a valid URL."),
            "{bad}"
        );
    }
    // A fragment and a query on a host with a port are fine.
    assert_eq!(website_url_error("https://example.com:443#top"), None);
    assert_eq!(website_url_error("https://example.com:8080?x=1"), None);
}
