use super::*;

/// What isn't an extension a demuxer or FFmpeg's HLS goes by reads as
/// "bin": none after the dot, a long one, or one with other characters.
#[test]
fn only_a_short_alphanumeric_extension_is_kept() {
    assert_eq!(extension_of("https://cdn.example/live/seg."), "bin");
    assert_eq!(extension_of("https://cdn.example/live/seg.segment"), "bin");
    assert_eq!(extension_of("https://cdn.example/live/seg.t-s"), "bin");
    assert_eq!(extension_of("https://cdn.example/live/seg.m4s#frag"), "m4s");
}
