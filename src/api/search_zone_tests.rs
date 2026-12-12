//! The Meetings tab's time zone by its Windows name.

use super::*;

#[test]
fn iana_zones_go_by_their_windows_names() {
    for (iana, windows) in [
        ("America/Vancouver", "Pacific Standard Time"),
        ("America/Boise", "Mountain Standard Time"),
        ("America/Phoenix", "US Mountain Standard Time"),
        ("America/Mexico_City", "Central Standard Time"),
        ("America/Detroit", "Eastern Standard Time"),
        ("America/Anchorage", "Alaskan Standard Time"),
        ("Pacific/Honolulu", "Hawaiian Standard Time"),
        ("America/Halifax", "Atlantic Standard Time"),
        ("America/Sao_Paulo", "E. South America Standard Time"),
        ("Europe/Lisbon", "GMT Standard Time"),
        ("Europe/Oslo", "W. Europe Standard Time"),
        ("Europe/Madrid", "Romance Standard Time"),
        ("Europe/Budapest", "Central European Standard Time"),
        ("Europe/Kyiv", "FLE Standard Time"),
        ("Europe/Bucharest", "GTB Standard Time"),
        ("Europe/Istanbul", "Turkey Standard Time"),
        ("Europe/Moscow", "Russian Standard Time"),
        ("Asia/Dubai", "Arabian Standard Time"),
        ("Asia/Calcutta", "India Standard Time"),
        ("Asia/Hong_Kong", "China Standard Time"),
        ("Asia/Singapore", "Singapore Standard Time"),
        ("Asia/Tokyo", "Tokyo Standard Time"),
        ("Asia/Seoul", "Korea Standard Time"),
        ("Australia/Melbourne", "AUS Eastern Standard Time"),
        ("Australia/Perth", "W. Australia Standard Time"),
        ("Pacific/Auckland", "New Zealand Standard Time"),
        ("Antarctica/Troll", "UTC"),
        ("", "UTC"),
    ] {
        assert_eq!(windows_zone(iana), windows, "{iana}");
    }
}
