//! OST engine: Teams protocol, auth, messaging, calling and media.
//!
//! The `teams-cli` binary and the desktop app are both thin front ends over
//! this library, so protocol fixes land in one place.

// Coverage runs (.github/workflows/coverage.yml) set `ost_coverage` and
// leave test code out of the measurement with `coverage(off)`.
#![cfg_attr(ost_coverage, feature(coverage_attribute))]
// Memory safety (docs/security/unsafe-audit.md): every unsafe operation
// sits in its own `unsafe {}` with a `// SAFETY:` comment saying why it is
// sound, also inside an `unsafe fn`.
#![deny(unsafe_op_in_unsafe_fn)]
#![warn(clippy::undocumented_unsafe_blocks)]

pub mod api;
pub mod auth;
pub mod calling;
pub mod clock;
pub mod config;
pub mod event_hub;
pub mod feedback;
pub mod help;
pub mod html_safe;
pub mod i18n;
pub mod identity;
pub mod log_file;
pub mod net;
pub mod policy;
pub mod private_files;
pub mod private_fs;
pub mod redact;
pub mod svg;
#[cfg(any(test, feature = "test-support"))]
#[doc(hidden)]
pub mod test_support;
pub mod text;
pub mod tls;
pub mod trouter;
pub mod tui;

/// A developer-only environment variable: the protocol research aids that
/// write traffic to disk (`OST_TROUTER_DUMP_DIR`, `OST_DUMP_RTP`,
/// `OST_DUMP_MIC`, `OST_CALL_DUMPS`), answer a call with SDES keys instead of DTLS
/// (`OST_SDES_ANSWER`), print contacts (`OST_PICKER_DEBUG`) or send calls to
/// another conversation service (`TEAMS_EPCONV_URL`). Read only in builds
/// with the `dev-hooks` feature (the desktop's test-harness builds turn it
/// on); release builds ignore them.
pub fn dev_env(name: &str) -> Option<std::ffi::OsString> {
    if cfg!(feature = "dev-hooks") {
        std::env::var_os(name)
    } else {
        None
    }
}

/// [`dev_env`] as text (None when it isn't UTF-8).
pub fn dev_env_string(name: &str) -> Option<String> {
    dev_env(name).and_then(|v| v.into_string().ok())
}
