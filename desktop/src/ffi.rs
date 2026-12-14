//! The C++ glue's boundary (docs/security/unsafe-audit.md): how a QObject
//! is handed to it as a `void *`, and how its calls into Rust keep a panic
//! from ending the app.

use core::ffi::c_void;
use core::pin::Pin;
use cxx_qt::casting::Upcast;

/// The address of the cxx-qt object `item`, as the C++ glue's `void *item`
/// parameters take it: the glue casts it to the object's base `B`
/// (QQuickItem *, QObject *), and its calls back into Rust cast it back to
/// `T`. Both are right only while the base sits at the object's address:
/// cxx-qt declares the class as `class T : public B, public CxxQtType<..>`,
/// so `B` is its primary base, at offset 0 in the Itanium C++ ABI. Checked
/// here in debug builds (tests and the test harness) on every call.
pub fn item_ptr<T: Upcast<B>, B>(item: Pin<&mut T>) -> *mut c_void {
    // SAFETY: only the address is taken; nothing is moved out of the pin.
    let this: *mut T = unsafe { item.get_unchecked_mut() };
    if cfg!(debug_assertions) {
        // SAFETY: `this` is a live T (from the reference above); upcast_ptr
        // only static_casts it to its base.
        let base = unsafe { T::upcast_ptr(this) };
        assert_eq!(
            base as usize, this as usize,
            "the C++ base must sit at the object's address"
        );
    }
    this.cast()
}

/// Run the body of a function C++ calls (an `extern "C"` callback). Rust
/// aborts the process when a panic reaches an `extern "C"` boundary; here
/// it stops instead, is logged, and the call returns `fallback`. The
/// callbacks change only Rust-side state, all of it safe types, so a body
/// cut short leaves no broken invariant for unsafe code to trip over.
pub fn guard<R>(name: &str, fallback: R, body: impl FnOnce() -> R) -> R {
    match std::panic::catch_unwind(std::panic::AssertUnwindSafe(body)) {
        Ok(r) => r,
        Err(e) => {
            let why = e
                .downcast_ref::<&str>()
                .map(|s| s.to_string())
                .or_else(|| e.downcast_ref::<String>().cloned())
                .unwrap_or_default();
            tracing::error!("{name}: a panic stopped at the C++ boundary: {why}");
            fallback
        }
    }
}

#[cfg(test)]
#[cfg_attr(ost_coverage, coverage(off))]
mod tests {
    use super::*;

    #[test]
    fn a_panic_in_a_callback_returns_the_fallback() {
        assert_eq!(guard("test", -1, || 7), 7);
        assert_eq!(guard("test", -1, || panic!("boom")), -1);
        let mut touched = false;
        guard("test", (), || touched = true);
        assert!(touched);
    }
}
