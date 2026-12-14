//! Rendering the recorder's edit (src/clipedit.cpp, FFmpeg): the parts of
//! the recordings in order, cut and joined, with music under them.

use std::ffi::CString;

unsafe extern "C" {
    fn ost_clip_render(
        graph: *const core::ffi::c_char,
        out: *const core::ffi::c_char,
        width: i32,
        height: i32,
        error: *mut core::ffi::c_char,
        error_len: i32,
    ) -> i32;
}

/// Render `graph` (outputs [v] and [a]) to the MP4 `out`.
pub fn render(graph: &str, out: &str, width: u32, height: u32) -> anyhow::Result<()> {
    let g = CString::new(graph)?;
    let o = CString::new(out)?;
    let mut err = vec![0u8; 512];
    // SAFETY: `g` and `o` are NUL-terminated and outlive the call; clipedit.cpp
    // writes at most `err.len()` bytes (NUL included) into `err`, which is
    // live and exclusively borrowed. The call blocks until the clip is made
    // and keeps none of the pointers.
    let r = unsafe {
        ost_clip_render(
            g.as_ptr(),
            o.as_ptr(),
            width as i32,
            height as i32,
            err.as_mut_ptr().cast(),
            err.len() as i32,
        )
    };
    if r != 0 {
        // Read within the buffer, NUL or not (no unsafe read past its end).
        let msg = std::ffi::CStr::from_bytes_until_nul(&err)
            .map(|m| m.to_string_lossy().into_owned())
            .unwrap_or_else(|_| String::from_utf8_lossy(&err).into_owned());
        anyhow::bail!("Couldn't make the clip: {msg}");
    }
    Ok(())
}

#[cfg(test)]
#[cfg_attr(ost_coverage, coverage(off))]
mod tests {
    use super::*;

    #[test]
    fn an_edit_renders_and_a_broken_one_fails_cleanly() {
        let dir = std::env::temp_dir().join(format!("ost-clip-edit-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let out = dir.join("clip.mp4");
        let out = out.to_str().unwrap();
        // A generated test pattern and tone (no camera, no microphone).
        render(
            "testsrc=size=64x64:rate=30:duration=0.3,format=yuv420p[v];\
             sine=frequency=440:sample_rate=48000:duration=0.3,\
             aformat=sample_fmts=fltp:sample_rates=48000:channel_layouts=stereo[a]",
            out,
            64,
            64,
        )
        .unwrap();
        assert!(std::fs::metadata(out).unwrap().len() > 0);
        // No [a] output: an error with its reason, not a crash or a hang.
        let e = render("testsrc=size=64x64:duration=0.1[v]", out, 64, 64).unwrap_err();
        assert!(e.to_string().starts_with("Couldn't make the clip: "), "{e}");
        // Pictures of another size or format than the encoder's are refused
        // (the encoder would read past their planes), as is sound that
        // isn't planar float.
        let tone = "sine=frequency=440:sample_rate=48000:duration=0.3,\
                    aformat=sample_fmts=fltp:sample_rates=48000:channel_layouts=stereo[a]";
        for (video, audio) in [
            (
                "testsrc=size=32x32:rate=30:duration=0.3,format=yuv420p[v]",
                tone,
            ),
            (
                "testsrc=size=64x64:rate=30:duration=0.3,format=rgb24[v]",
                tone,
            ),
            (
                "testsrc=size=64x64:rate=30:duration=0.3,format=yuv420p[v]",
                "sine=frequency=440:sample_rate=48000:duration=0.3,\
                 aformat=sample_fmts=s16:sample_rates=48000:channel_layouts=stereo[a]",
            ),
        ] {
            let e = render(&format!("{video};{audio}"), out, 64, 64).unwrap_err();
            assert!(
                e.to_string().starts_with("Couldn't make the clip: Edit: "),
                "{e}"
            );
        }
        let _ = std::fs::remove_dir_all(&dir);
    }
}
