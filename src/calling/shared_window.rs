//! Which window a window share is showing, for Teams' sharer border around
//! it (TASK-0626). Teams frames the shared window with its own border
//! window (ScreenBorderWindow, 2 px of yellow over the window's visible
//! frame). On Linux the ScreenCast portal doesn't say which window was
//! picked: KDE's returns only `source_type` for a window stream, and KWin
//! names the PipeWire stream after the app (`kwin-screencast-<desktop file
//! name>`). What does name the window is the portal's restore data, kept
//! when the app asks to persist the share (the picker looks the same: its
//! "Allow the application to do this without asking next time" box shows
//! whatever the app asks, checked by default): KDE's payload holds
//! `windows`, each the window's app id and title (`WindowRestoreInfo`,
//! QDataStream-serialised). That names a KWin window, whose frame KWin's
//! scripting reports and follows.

/// The shared window as the portal's restore data names it.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct SharedWindow {
    pub app_id: String,
    pub title: String,
}

/// The QMetaType name KDE's portal registers for its window list; Qt's
/// QDataStream writes it (NUL-terminated, length first) before the list.
const WINDOW_LIST_TYPE: &[u8] = b"QList<WindowRestoreInfo>\0";

fn read_u32(b: &[u8], at: &mut usize) -> Option<u32> {
    let v = u32::from_be_bytes(b.get(*at..*at + 4)?.try_into().ok()?);
    *at += 4;
    Some(v)
}

/// A QDataStream QString: its byte length (0xFFFFFFFF for a null string),
/// then UTF-16 big-endian.
fn read_qstring(b: &[u8], at: &mut usize) -> Option<String> {
    let len = read_u32(b, at)?;
    if len == u32::MAX {
        return Some(String::new());
    }
    let len = usize::try_from(len).ok()?;
    if len % 2 != 0 {
        return None;
    }
    let raw = b.get(*at..*at + len)?;
    *at += len;
    let units: Vec<u16> = raw
        .chunks_exact(2)
        .map(|c| u16::from_be_bytes([c[0], c[1]]))
        .collect();
    String::from_utf16(&units).ok()
}

/// The windows in KDE's screen-cast restore data, wherever its serialised
/// payload sits in `bytes` (the D-Bus encoding of the permission store's
/// data, or the payload itself): after the type name, the list's length,
/// then each window's app id and title.
pub fn kde_restore_windows(bytes: &[u8]) -> Vec<SharedWindow> {
    let Some(pos) = bytes
        .windows(WINDOW_LIST_TYPE.len())
        .position(|w| w == WINDOW_LIST_TYPE)
    else {
        return Vec::new();
    };
    let mut at = pos + WINDOW_LIST_TYPE.len();
    let Some(count) = read_u32(bytes, &mut at) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    // (A list longer than the data can hold is a misread: stop at the end.)
    for _ in 0..count.min(64) {
        let (Some(app_id), Some(title)) =
            (read_qstring(bytes, &mut at), read_qstring(bytes, &mut at))
        else {
            break;
        };
        out.push(SharedWindow { app_id, title });
    }
    out
}

/// A window as KWin's scripting lists it.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct KWinWindow {
    /// KWin's internalId (a UUID).
    pub id: String,
    pub desktop_file_name: String,
    pub resource_class: String,
    pub caption: String,
    /// The active window now.
    pub active: bool,
}

impl KWinWindow {
    /// The portal's app id is KWin's desktop file name, or the X11 class
    /// for an Xwayland window.
    fn is_app(&self, app_id: &str) -> bool {
        !app_id.is_empty()
            && (self.desktop_file_name == app_id
                || self.resource_class.eq_ignore_ascii_case(app_id))
    }
}

/// The KWin window the share shows, or none rather than a wrong one:
/// the one window with the app id and the title; several of those, the
/// active one; none with the title (it may have changed), the app's only
/// window, or its active one; otherwise none.
pub fn choose_window(windows: &[KWinWindow], shared: &SharedWindow) -> Option<String> {
    let pick = |c: Vec<&KWinWindow>| -> Option<String> {
        match c.as_slice() {
            [one] => Some(one.id.clone()),
            [] => None,
            many => {
                let active: Vec<&&KWinWindow> = many.iter().filter(|w| w.active).collect();
                (active.len() == 1).then(|| active[0].id.clone())
            }
        }
    };
    let app: Vec<&KWinWindow> = windows
        .iter()
        .filter(|w| w.is_app(&shared.app_id))
        .collect();
    let titled: Vec<&KWinWindow> = app
        .iter()
        .copied()
        .filter(|w| w.caption == shared.title)
        .collect();
    if titled.is_empty() {
        pick(app)
    } else {
        pick(titled)
    }
}

#[cfg(test)]
#[cfg_attr(ost_coverage, coverage(off))]
mod tests {
    use super::*;

    fn qstring(s: &str) -> Vec<u8> {
        let units: Vec<u8> = s.encode_utf16().flat_map(|u| u.to_be_bytes()).collect();
        let mut b = (units.len() as u32).to_be_bytes().to_vec();
        b.extend(units);
        b
    }

    /// KDE's payload as QDataStream writes a QVariantMap with one
    /// `windows` entry (a user type: its id, not null, its type name).
    fn payload(windows: &[(&str, &str)]) -> Vec<u8> {
        let mut b = 1u32.to_be_bytes().to_vec();
        b.extend(qstring("windows"));
        b.extend(65536u32.to_be_bytes());
        b.push(0);
        b.extend((WINDOW_LIST_TYPE.len() as u32).to_be_bytes());
        b.extend(WINDOW_LIST_TYPE);
        b.extend((windows.len() as u32).to_be_bytes());
        for (a, t) in windows {
            b.extend(qstring(a));
            b.extend(qstring(t));
        }
        b
    }

    #[test]
    fn kdes_restore_data_names_the_shared_window() {
        let mut d = vec![0x28, 0, 0, 0, 3, b'K', b'D', b'E', 0];
        d.extend(payload(&[("org.kde.konsole", "~ : bash — Konsole")]));
        assert_eq!(
            kde_restore_windows(&d),
            [SharedWindow {
                app_id: "org.kde.konsole".into(),
                title: "~ : bash — Konsole".into()
            }]
        );
        // A null title (0xFFFFFFFF) reads as empty.
        let mut n = payload(&[]);
        let cut = n.len() - 4;
        n.truncate(cut);
        n.extend(1u32.to_be_bytes());
        n.extend(qstring("meetx-pattern"));
        n.extend(u32::MAX.to_be_bytes());
        assert_eq!(kde_restore_windows(&n)[0].title, "");
        // No window list (a screen share), or a cut-off one.
        assert!(kde_restore_windows(b"outputs").is_empty());
        let full = payload(&[("a", "b")]);
        assert!(kde_restore_windows(&full[..full.len() - 3]).is_empty());
    }

    fn w(id: &str, app: &str, caption: &str, active: bool) -> KWinWindow {
        KWinWindow {
            id: id.into(),
            desktop_file_name: app.into(),
            resource_class: String::new(),
            caption: caption.into(),
            active,
        }
    }

    #[test]
    fn the_shared_window_is_named_only_when_it_is_certain() {
        let shared = SharedWindow {
            app_id: "org.kde.kate".into(),
            title: "notes.txt — Kate".into(),
        };
        let other = w("x", "org.kde.dolphin", "notes.txt — Kate", true);
        // One window with the app and title.
        let one = [
            w("a", "org.kde.kate", "notes.txt — Kate", false),
            other.clone(),
        ];
        assert_eq!(choose_window(&one, &shared).as_deref(), Some("a"));
        // Two such windows: the active one, else none.
        let two = [
            w("a", "org.kde.kate", "notes.txt — Kate", false),
            w("b", "org.kde.kate", "notes.txt — Kate", true),
        ];
        assert_eq!(choose_window(&two, &shared).as_deref(), Some("b"));
        let two_idle = [
            w("a", "org.kde.kate", "notes.txt — Kate", false),
            w("b", "org.kde.kate", "notes.txt — Kate", false),
        ];
        assert_eq!(choose_window(&two_idle, &shared), None);
        // The title changed since the pick: the app's only window.
        let renamed = [
            w("a", "org.kde.kate", "notes.txt * — Kate", false),
            other.clone(),
        ];
        assert_eq!(choose_window(&renamed, &shared).as_deref(), Some("a"));
        // ... but not among several of the app's windows unless one is
        // active.
        let several = [
            w("a", "org.kde.kate", "one — Kate", false),
            w("b", "org.kde.kate", "two — Kate", false),
        ];
        assert_eq!(choose_window(&several, &shared), None);
        // An Xwayland window: the class, any case.
        let x11 = [KWinWindow {
            id: "c".into(),
            resource_class: "Org.Kde.Kate".into(),
            caption: "notes.txt — Kate".into(),
            ..Default::default()
        }];
        assert_eq!(choose_window(&x11, &shared).as_deref(), Some("c"));
        // No app id: nothing.
        assert_eq!(choose_window(&one, &SharedWindow::default()), None);
    }
}
