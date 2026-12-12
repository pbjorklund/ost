//! The badge's properties and the Exec value's escapes, as desktop
//! environments read them.

use super::*;

#[test]
fn the_badge_hides_at_zero() {
    let p = properties(5);
    assert_eq!(p["count"], Variant::from(5i64));
    assert_eq!(p["count-visible"], Variant::from(true));
    let p = properties(0);
    assert_eq!(p["count"], Variant::from(0i64));
    assert_eq!(p["count-visible"], Variant::from(false));
    // Never a negative count.
    let p = properties(-3);
    assert_eq!(p["count"], Variant::from(0i64));
    assert_eq!(p["count-visible"], Variant::from(false));
}

/// Query answers the app's URI and the count last shown.
#[test]
fn query_tells_the_current_count() {
    COUNT.store(7, Ordering::Relaxed);
    let (uri, props) = Entry.query();
    assert_eq!(uri, APP_URI);
    assert_eq!(
        i64::try_from(props["count"].try_clone().unwrap()).unwrap(),
        7
    );
    assert!(bool::try_from(props["count-visible"].try_clone().unwrap()).unwrap());
    COUNT.store(0, Ordering::Relaxed);
}

/// The desktop-entry string's escapes (\s \n \t \r \\), an unknown or a
/// trailing backslash kept, and `%%` read as `%`.
#[test]
fn exec_values_are_unescaped() {
    assert_eq!(
        entry_exec("Exec=/opt/a\\sb/ost %u\n"),
        Some(PathBuf::from("/opt/a"))
    );
    assert_eq!(
        entry_exec("Exec=\"/opt/a\\\\sb/100%%/ost\" %u\n"),
        Some(PathBuf::from("/opt/asb/100%/ost"))
    );
    assert_eq!(
        entry_exec("Exec=\"/opt/t\\tn\\nr\\r/x\\q\"\n"),
        Some(PathBuf::from("/opt/t\tn\nr\r/xq"))
    );
    assert_eq!(
        entry_exec("Exec=/opt/end\\"),
        Some(PathBuf::from("/opt/end\\"))
    );
    assert_eq!(entry_exec("Exec=\n"), None);
    assert_eq!(entry_exec("Exec=\"\"\n"), None);
    // Paths an entry can't hold.
    assert_eq!(exec_value(Path::new("/opt/100%/ost")), None);
    assert_eq!(exec_value(Path::new("/opt/a\nb")), None);
    assert_eq!(entry_text(Path::new("/opt/a\tb"), &[]), None);
}

/// The data folders: $XDG_DATA_HOME (else ~/.local/share), then
/// $XDG_DATA_DIRS (else the standard two), empty entries skipped.
#[test]
fn data_folders_follow_the_xdg_order() {
    let (home, dirs) = data_dirs();
    match std::env::var_os("XDG_DATA_HOME").filter(|d| !d.is_empty()) {
        Some(d) => assert_eq!(home, Some(PathBuf::from(d))),
        None => assert_eq!(
            home,
            std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".local/share"))
        ),
    }
    match std::env::var("XDG_DATA_DIRS")
        .ok()
        .filter(|d| !d.is_empty())
    {
        Some(d) => assert_eq!(
            dirs,
            d.split(':')
                .filter(|x| !x.is_empty())
                .map(PathBuf::from)
                .collect::<Vec<_>>()
        ),
        None => assert_eq!(
            dirs,
            [
                PathBuf::from("/usr/local/share"),
                PathBuf::from("/usr/share")
            ]
        ),
    }
}
