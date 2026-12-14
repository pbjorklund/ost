//! camera_pw against a real PipeWire server: the device fixtures'
//! (tools/coverage/fixtures.sh) camera, a videotestsrc node, found in the
//! camera list and streamed. Ignored unless built for the Coverage workflow
//! (`--cfg ost_coverage`), which starts the fixtures first; elsewhere, start
//! them and run with `--include-ignored`.

use super::*;

/// The fixture camera as the camera list has it.
fn fixture_camera() -> PwCamera {
    let name = std::env::var("OST_FIXTURE_CAMERA_NODE")
        .expect("OST_FIXTURE_CAMERA_NODE (start tools/coverage/fixtures.sh first)");
    let list = cameras(Duration::from_secs(15)).expect("PipeWire's camera list");
    list.into_iter()
        .find(|c| c.node_name == name)
        .unwrap_or_else(|| panic!("{name} isn't in the camera list"))
}

/// Capture from `cam` at most `w`x`h` until a frame comes (or 15 s pass),
/// then stop; the frame.
fn one_frame(cam: &PwCamera, w: u32, h: u32) -> YuvFrame {
    let (tx, rx) = mpsc::sync_channel(4);
    let stop = Arc::new(AtomicBool::new(false));
    let thread = capture(cam, w, h, 15, tx, stop.clone(), None).expect("the stream starts");
    let frame = rx
        .recv_timeout(Duration::from_secs(15))
        .expect("a frame from the fixture camera");
    stop.store(true, Ordering::Relaxed);
    super::super::camera::finish_thread(thread, super::super::camera::STOP_WAIT);
    frame
}

#[test]
#[cfg_attr(
    not(ost_coverage),
    ignore = "needs the device fixtures (tools/coverage/fixtures.sh)"
)]
fn a_pipewire_video_source_in_the_camera_role_is_a_virtual_camera() {
    let cam = fixture_camera();
    assert_eq!(cam.name, "OST fixture camera");
    // No device behind it: a virtual camera, listed after real ones, with
    // no V4L2 node.
    assert_eq!(cam.api, "");
    assert!(cam.virtual_camera);
    assert!(cam.v4l2_path.is_none() && cam.devids.is_empty());
    assert!(!cam.serial.is_empty(), "a stream targets its object.serial");
    // PipeWire's V4L2 nodes come from the same list: only device nodes,
    // never the fixture camera.
    assert!(v4l2_nodes().iter().all(|n| n.path.starts_with("/dev/")));
}

#[test]
#[cfg_attr(
    not(ost_coverage),
    ignore = "needs the device fixtures (tools/coverage/fixtures.sh)"
)]
fn the_camera_streams_i420_frames_no_bigger_than_asked_and_opens_again() {
    let cam = fixture_camera();
    for (w, h) in [(320, 240), (640, 480)] {
        let frame = one_frame(&cam, w, h);
        assert!(frame.width > 0 && frame.height > 0);
        assert!(
            frame.width <= w && frame.height <= h,
            "{}x{} for {w}x{h}",
            frame.width,
            frame.height
        );
        // Planar I420: a full Y plane and quarter-size U and V planes.
        let (fw, fh) = (frame.width as usize, frame.height as usize);
        assert_eq!(
            frame.data.len(),
            fw * fh + 2 * (fw.div_ceil(2) * fh.div_ceil(2))
        );
    }
}

#[test]
#[cfg_attr(
    not(ost_coverage),
    ignore = "needs the device fixtures (tools/coverage/fixtures.sh)"
)]
fn a_camera_that_isnt_there_never_falls_back_to_another() {
    // The stream targets a camera PipeWire doesn't have; with
    // node.dont-fallback it isn't linked to the fixture camera instead.
    let mut gone = fixture_camera();
    gone.node_name = "ost-fixture-no-such-camera".into();
    gone.serial = "4294967000".into();
    let (tx, rx) = mpsc::sync_channel(4);
    let stop = Arc::new(AtomicBool::new(false));
    // Refused at once, or left waiting for a camera that never comes.
    if let Ok(thread) = capture(&gone, 320, 240, 15, tx, stop.clone(), None) {
        assert!(
            rx.recv_timeout(Duration::from_secs(3)).is_err(),
            "frames came from another camera"
        );
        stop.store(true, Ordering::Relaxed);
        super::super::camera::finish_thread(thread, super::super::camera::STOP_WAIT);
    }
}
