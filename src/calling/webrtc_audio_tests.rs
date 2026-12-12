//! Two WebRTC audio sessions calling each other over local UDP sockets
//! (ICE, DTLS-SRTP, Opus), and the receive and send loops driven packet by
//! packet. No device is opened: in test builds the session's microphone and
//! speaker are channels from [`devices`].

use super::*;
#[cfg(feature = "audio")]
use std::cell::RefCell;
#[cfg(feature = "audio")]
use std::collections::VecDeque;
use std::sync::mpsc as std_mpsc;

#[cfg(feature = "audio")]
type Mic = std_mpsc::Receiver<Vec<i16>>;
#[cfg(feature = "audio")]
type Speaker = std_mpsc::SyncSender<Vec<[i16; 2]>>;

#[cfg(feature = "audio")]
thread_local! {
    /// The microphones and speakers the next sessions started on this
    /// thread take, in order.
    static DEVICES: RefCell<VecDeque<(Mic, Speaker)>> = const { RefCell::new(VecDeque::new()) };
}

/// What a session started in a test takes in place of its devices: the
/// next channels a test queued, else none (silence, nothing played).
#[cfg(feature = "audio")]
#[allow(clippy::type_complexity)]
pub(super) fn devices() -> (
    (Option<audio::AudioCapture>, Option<Mic>),
    (Option<audio::AudioPlayback>, Option<Speaker>),
) {
    match DEVICES.with(|d| d.borrow_mut().pop_front()) {
        Some((mic, spk)) => ((None, Some(mic)), (None, Some(spk))),
        None => ((None, None), (None, None)),
    }
}

/// The test's ends of a session's microphone and speaker.
#[cfg(feature = "audio")]
pub(in crate::calling) struct Devices {
    pub(in crate::calling) mic: std_mpsc::Sender<Vec<i16>>,
    pub(in crate::calling) speaker: std_mpsc::Receiver<Vec<[i16; 2]>>,
}

/// Queues channels for the next session started on this thread.
#[cfg(feature = "audio")]
pub(in crate::calling) fn give_devices() -> Devices {
    let (mic, mic_rx) = std_mpsc::channel();
    let (spk_tx, speaker) = std_mpsc::sync_channel(512);
    DEVICES.with(|d| d.borrow_mut().push_back((mic_rx, spk_tx)));
    Devices { mic, speaker }
}

pub(in crate::calling) async fn local(n: u32, receive_video: bool) -> LocalAudio {
    let socket = UdpSocket::bind("127.0.0.1:0").await.unwrap();
    let port = socket.local_addr().unwrap().port();
    LocalAudio {
        socket: Arc::new(socket),
        ufrag: format!("uf{n}"),
        pwd: format!("{n}").repeat(24),
        ssrc: 1000 * n,
        video_ssrc: 1000 * n + 1,
        share_ssrc: 1000 * n + 2,
        receive_video,
        camera_on: false,
        dtmf_pt: Some(PT_DTMF_DEFAULT),
        meeting: false,
        twcc_id: super::super::twcc::EXTENSION_ID,
        answered_pts: None,
        start_muted: false,
        start_held: false,
        candidates: vec![ice::IceCandidate {
            foundation: "1".into(),
            component: 1,
            transport: ice::Transport::Udp,
            priority: 2130706431,
            address: "127.0.0.1".into(),
            port,
            candidate_type: ice::CandidateType::Host,
            raddr: None,
            rport: None,
        }],
        identity: DtlsIdentity::generate().unwrap(),
    }
}

/// A 20 ms frame of a 440 Hz tone at the call rate.
#[cfg(feature = "audio")]
pub(in crate::calling) fn tone(n: usize) -> Vec<i16> {
    (0..super::super::audio_codec::FRAME)
        .map(|i| {
            let t = (n * super::super::audio_codec::FRAME + i) as f64 / 48_000.0;
            (8000.0 * (2.0 * std::f64::consts::PI * 440.0 * t).sin()) as i16
        })
        .collect()
}

#[cfg(feature = "audio")]
pub(in crate::calling) fn rms(frame: &[[i16; 2]]) -> f64 {
    if frame.is_empty() {
        return 0.0;
    }
    let sum: f64 = frame
        .iter()
        .map(|s| f64::from(s[0]) * f64::from(s[0]))
        .sum();
    (sum / frame.len() as f64).sqrt()
}

/// Feeds `mic` a tone for up to five seconds until `speaker` plays one
/// louder than `level`.
#[cfg(feature = "audio")]
pub(in crate::calling) async fn hear_tone(
    mic: &std_mpsc::Sender<Vec<i16>>,
    speaker: &std_mpsc::Receiver<Vec<[i16; 2]>>,
) -> f64 {
    for n in 0..250 {
        mic.send(tone(n)).unwrap();
        tokio::time::sleep(Duration::from_millis(20)).await;
        while let Ok(f) = speaker.try_recv() {
            let level = rms(&f);
            if level > 1000.0 {
                return level;
            }
        }
    }
    panic!("the tone never played");
}

/// Two sessions in a call: A offered, B answered.
pub(in crate::calling) async fn call(
    la: LocalAudio,
    lb: LocalAudio,
    offer_sdp: &str,
    answer_sdp: &str,
) -> (WebRtcAudioSession, WebRtcAudioSession) {
    let offer = WebRtcOffer::parse(offer_sdp).unwrap();
    let answer = WebRtcOffer::parse(answer_sdp).unwrap();
    let (a, b) = tokio::time::timeout(Duration::from_secs(30), async {
        tokio::join!(
            WebRtcAudioSession::start_as_offerer(la, answer),
            WebRtcAudioSession::start(lb, offer)
        )
    })
    .await
    .expect("the call connects in time");
    let (a, b) = (a.unwrap(), b.unwrap());
    a.set_local_sdp(offer_sdp);
    b.set_local_sdp(answer_sdp);
    (a, b)
}

// Opus and the substituted devices exist only with the audio feature.
#[cfg(feature = "audio")]
#[tokio::test]
async fn an_audio_call_connects_and_carries_opus_both_ways() {
    let (da, db) = (give_devices(), give_devices());
    let (la, lb) = (local(1, false).await, local(2, false).await);
    let offer_sdp = la.offer_sdp();
    let answer_sdp = lb.answer_sdp(&WebRtcOffer::parse(&offer_sdp).unwrap());
    // Opus, as the offer put it first (with audio built in).
    assert!(answer_sdp.contains("opus/48000/2"), "{answer_sdp}");
    let (a, b) = call(la, lb, &offer_sdp, &answer_sdp).await;

    // A's tone plays at B, and B's at A.
    hear_tone(&da.mic, &db.speaker).await;
    hear_tone(&db.mic, &da.speaker).await;
    let (sa, sb) = (a.stats().await, b.stats().await);
    assert!(sa.packets_sent > 0 && sb.packets_sent > 0);
    assert!(sa.packets_received > 0 && sb.packets_received > 0);
    assert!(sa.audio_bytes_sent > 0);
    assert!(sb.audio_samples_received > 0);
    // (A packet sent while B's DTLS keys were still being set can't be
    // decrypted; on a slow machine a few are. The rest are.)
    assert!(
        sb.packets_undecryptable < sb.packets_received,
        "{} of {}",
        sb.packets_undecryptable,
        sb.packets_received
    );
    assert_eq!(
        a.network_strength(),
        super::super::network_quality::Strength::Good
    );

    // Both sides' DTLS sessions give the same verification numbers, shown
    // only once the call is end-to-end encrypted.
    assert!(a.e2ee_numbers().is_empty());
    a.set_e2ee(true);
    b.set_e2ee(true);
    assert!(a.is_e2ee());
    assert_eq!(a.e2ee_numbers().len(), 5);
    assert_eq!(a.e2ee_numbers(), b.e2ee_numbers());

    // Muted: A sends silence, which plays quiet at B.
    a.set_muted(true);
    assert!(a.is_muted());
    for n in 0..15 {
        da.mic.send(tone(n)).unwrap();
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    while db.speaker.try_recv().is_ok() {}
    for n in 0..10 {
        da.mic.send(tone(n)).unwrap();
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    let quiet: Vec<f64> = db.speaker.try_iter().map(|f| rms(&f)).collect();
    assert!(!quiet.is_empty());
    assert!(quiet.iter().all(|&l| l < 500.0), "{quiet:?}");
    a.set_muted(false);

    // Held at B: nothing of A plays there, then it plays again.
    b.set_held(true);
    assert!(b.is_held());
    tokio::time::sleep(Duration::from_millis(60)).await;
    while db.speaker.try_recv().is_ok() {}
    for n in 0..10 {
        da.mic.send(tone(n)).unwrap();
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    assert!(db.speaker.try_recv().is_err(), "a held call played audio");
    b.set_held(false);
    hear_tone(&da.mic, &db.speaker).await;

    // Dial-pad tones were negotiated (telephone-event/48000 with Opus).
    assert!(a.can_dtmf());
    a.send_dtmf('7').unwrap();
    a.send_dtmf('#').unwrap();
    assert!(format!("{}", a.send_dtmf('x').unwrap_err()).contains("Not a dial-pad key"));
    // The tones go out and the call carries on.
    let before = b.stats().await.packets_received;
    tokio::time::sleep(Duration::from_millis(400)).await;
    assert!(b.stats().await.packets_received > before + 10);
}

/// A call asked to start muted sends silence from its very first frame
/// (the caller's own set_muted comes only once the session is up), and one
/// asked to start held plays nothing from the start.
#[cfg(feature = "audio")]
#[tokio::test]
async fn a_call_started_muted_or_held_is_so_from_the_first_frame() {
    // Started muted: from the first frame B hears only silence from A,
    // even of a tone waiting in A's microphone before the call connected.
    let (da, db) = (give_devices(), give_devices());
    let (mut la, lb) = (local(11, false).await, local(12, false).await);
    la.start_muted = true;
    let offer_sdp = la.offer_sdp();
    let answer_sdp = lb.answer_sdp(&WebRtcOffer::parse(&offer_sdp).unwrap());
    for n in 0..5 {
        da.mic.send(tone(n)).unwrap();
    }
    let (a, _b) = call(la, lb, &offer_sdp, &answer_sdp).await;
    assert!(a.is_muted() && !a.is_held());
    for n in 0..25 {
        da.mic.send(tone(n)).unwrap();
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    let levels: Vec<f64> = db.speaker.try_iter().map(|f| rms(&f)).collect();
    assert!(levels.iter().all(|&l| l < 500.0), "{levels:?}");
    // Unmuted: A's tone plays at B.
    a.set_muted(false);
    hear_tone(&da.mic, &db.speaker).await;
    drop(a);

    // Started held: C sends nothing from the start, so D never hears C's
    // tone, until C is taken off hold.
    let (dc, dd) = (give_devices(), give_devices());
    let (mut lc, ld) = (local(13, false).await, local(14, false).await);
    lc.start_held = true;
    let offer_sdp = lc.offer_sdp();
    let answer_sdp = ld.answer_sdp(&WebRtcOffer::parse(&offer_sdp).unwrap());
    for n in 0..5 {
        dc.mic.send(tone(n)).unwrap();
    }
    let (c, _d) = call(lc, ld, &offer_sdp, &answer_sdp).await;
    assert!(c.is_held() && !c.is_muted());
    for n in 0..25 {
        dc.mic.send(tone(n)).unwrap();
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    let levels: Vec<f64> = dd.speaker.try_iter().map(|f| rms(&f)).collect();
    assert!(levels.iter().all(|&l| l < 500.0), "{levels:?}");
    c.set_held(false);
    hear_tone(&dc.mic, &dd.speaker).await;
}

#[tokio::test]
async fn an_audio_only_call_refuses_video_changes_and_answers_reoffers() {
    let (la, lb) = (local(3, false).await, local(4, false).await);
    let offer_sdp = la.offer_sdp();
    let answer_sdp = lb.answer_sdp(&WebRtcOffer::parse(&offer_sdp).unwrap());
    let (mut a, b) = call(la, lb, &offer_sdp, &answer_sdp).await;

    assert!(!a.can_send_video());
    assert!(!a.can_share());
    assert!(!a.camera_on() && !a.is_sharing() && !a.share_ended());
    assert!(!a.camera_negotiated());
    assert_eq!(a.negotiated_after(Reoffer::Camera(true)), (true, false));
    assert_eq!(a.negotiated_after(Reoffer::Share(true)), (false, true));
    assert_eq!(a.negotiated_after(Reoffer::Unmixed(true)), (false, false));
    // Without the video feature every re-offer is refused alike.
    #[cfg(not(feature = "video"))]
    assert_eq!(
        format!("{}", a.reoffer(Reoffer::Camera(true)).unwrap_err()),
        "OST was built without video"
    );
    #[cfg(feature = "video")]
    {
        let err = |r: Result<String>| format!("{}", r.unwrap_err());
        assert_eq!(
            err(a.reoffer(Reoffer::Camera(true))),
            "This call has no video"
        );
        assert_eq!(
            err(a.reoffer(Reoffer::Share(true))),
            "This call has no screen-sharing line"
        );
        assert_eq!(
            err(a.reoffer(Reoffer::Unmixed(true))),
            "Only meetings send each speaker's own audio"
        );
        assert!(!a.reoffer_pending());
        assert!(a.take_reoffer_answer("v=0\r\n").is_err());
        // Turning a camera off that isn't on is fine; on needs video.
        a.set_camera(false, None).unwrap();
        assert!(format!("{}", a.set_camera(true, None).unwrap_err()).contains("no video"));
    }
    a.stop_share();
    assert_eq!(a.camera_device(), None);

    // No meeting, no data channel: nothing to show or send on one.
    assert!(!a.is_meeting());
    assert!(!a.unmixed());
    assert!(a.show_videos(&[(1, 2)]).is_empty());
    a.show_share(Some(3));
    a.control_video(5, "max-fs=3600");
    assert!(!a.send_real_time_text("hi"));
    assert!(!a.send_sign_language(true, 500));
    assert_eq!(a.data_source_id(), None);

    // B answers A's hold (sendonly) and resume, mirroring its own answer.
    let hold = offer_sdp
        .replace("a=sendrecv", "a=sendonly")
        .replace(" 2 IN IP4", " 3 IN IP4");
    let answer = b.answer_reoffer(&hold).unwrap();
    assert!(b.is_held_by_peer());
    assert!(answer.contains("a=recvonly"), "{answer}");
    assert!(answer.contains("a=setup:active"), "{answer}");
    let answer = b.answer_reoffer(&offer_sdp).unwrap();
    assert!(!b.is_held_by_peer());
    assert!(answer.contains("a=sendrecv"), "{answer}");
    b.set_held_by_peer(true);
    assert!(b.is_held_by_peer());

    // The content type of the call's offers: ours follow the last one.
    assert_eq!(
        a.offer_content_type(),
        super::super::signaling::OFFER_CONTENT_TYPE
    );
    a.set_offer_content_type("  ");
    assert_eq!(
        a.offer_content_type(),
        super::super::signaling::OFFER_CONTENT_TYPE
    );
    a.set_offer_content_type(" application/sdp-ngc-0.5 ");
    assert_eq!(a.offer_content_type(), "application/sdp-ngc-0.5");

    // A processor's mids, once known, name our lines on the wire.
    assert_eq!(a.wire_mid("0"), "0");
    a.set_mid_map(MidMap {
        pairs: vec![("1".into(), "0".into())],
    });
    assert_eq!(a.wire_mid("0"), "1");
    assert_eq!(a.wire_mid("7"), "7");

    // Superseded: dropping it leaves the call's shared state alone.
    a.supersede();
    drop(a);
}

#[tokio::test]
async fn reanswers_need_an_earlier_answer() {
    let (la, lb) = (local(5, false).await, local(6, false).await);
    let offer_sdp = la.offer_sdp();
    let answer_sdp = lb.answer_sdp(&WebRtcOffer::parse(&offer_sdp).unwrap());
    let offer = WebRtcOffer::parse(&offer_sdp).unwrap();
    let answer = WebRtcOffer::parse(&answer_sdp).unwrap();
    let (a, b) = tokio::join!(
        WebRtcAudioSession::start_as_offerer(la, answer),
        WebRtcAudioSession::start(lb, offer)
    );
    let (a, _b) = (a.unwrap(), b.unwrap());
    let err = a.answer_reoffer(&offer_sdp).unwrap_err();
    assert_eq!(format!("{err}"), "No earlier SDP to answer with");
}

/// `sdp` re-offered with a data line (mid 9, SCTP, source `ssrc`), in the
/// BUNDLE group or not, as Teams desktop asks for one in a 1:1 call.
fn with_data_offer(sdp: &str, bundled: bool, ssrc: u32) -> String {
    let group = sdp
        .lines()
        .find(|l| l.starts_with("a=group:BUNDLE"))
        .unwrap();
    let grouped = if bundled {
        format!("{group} 9")
    } else {
        group.to_string()
    };
    sdp.replace(group, &grouped)
        .replace(" 2 IN IP4", " 3 IN IP4")
        + &format!(
            "m=x-data 9 RTP/SAVP 127\r\na=mid:9\r\na=label:data\r\n\
             a=x-data-protocol: rtp sctp\r\na=x-ssrc-range:{ssrc}-{ssrc}\r\n"
        )
}

#[tokio::test]
async fn a_one_to_one_call_takes_its_data_line_in_its_dtls_session() {
    let (la, lb) = (local(9, false).await, local(10, false).await);
    let offer_sdp = la.offer_sdp();
    let answer_sdp = lb.answer_sdp(&WebRtcOffer::parse(&offer_sdp).unwrap());
    let (a, b) = call(la, lb, &offer_sdp, &answer_sdp).await;
    // No channel yet: nothing to send real-time text on.
    assert!(!b.send_real_time_text("hi"));

    // Outside BUNDLE it's turned down.
    let unbundled = b
        .answer_reoffer(&with_data_offer(&offer_sdp, false, 4000))
        .unwrap();
    assert!(unbundled.contains("m=x-data 0 "), "{unbundled}");
    assert!(!b.send_real_time_text("hi"));

    // Bundled: each side answers with its own data line and opens the
    // channel in the call's DTLS session.
    let b_answer = b
        .answer_reoffer(&with_data_offer(&offer_sdp, true, 4000))
        .unwrap();
    assert!(b_answer.contains("a=x-data-protocol:sctp"), "{b_answer}");
    assert!(
        b_answer.contains("a=x-ssrc-range:10001-10001"),
        "{b_answer}"
    );
    assert!(b_answer.contains("a=setup:active"), "{b_answer}");
    let a_answer = a
        .answer_reoffer(&with_data_offer(&answer_sdp, true, 10001))
        .unwrap();
    assert!(a_answer.contains("a=setup:passive"), "{a_answer}");
    assert!(a_answer.contains("a=x-ssrc-range:9001-9001"), "{a_answer}");
    assert!(b.send_real_time_text("hi"));
    assert!(a.send_real_time_text("hello"));
    // Held and resumed with the channel open.
    a.set_held(true);
    a.set_held(false);
    // Asked again: answered the same, without a second channel.
    let again = b
        .answer_reoffer(&with_data_offer(&offer_sdp, true, 4000))
        .unwrap();
    assert!(again.contains("a=x-ssrc-range:10001-10001"), "{again}");
    // A 1:1 channel has no data source of ours to name.
    assert_eq!(b.data_source_id(), None);
}

#[cfg(feature = "video")]
#[tokio::test]
async fn a_video_call_negotiates_camera_and_share_changes_by_reoffer() {
    let (la, lb) = (local(7, true).await, local(8, true).await);
    let offer_sdp = la.offer_sdp_with_video();
    let parsed = WebRtcOffer::parse(&offer_sdp).unwrap();
    assert!(parsed.video.is_some() && parsed.sharing.is_some());
    let answer_sdp = lb.answer_sdp_with(&parsed, true);
    let (a, b) = call(la, lb, &offer_sdp, &answer_sdp).await;
    assert!(a.can_send_video() && b.can_send_video());
    #[cfg(feature = "screencast")]
    assert!(a.can_share());

    // Camera on: A re-offers, B answers receiving it, A takes the answer.
    let reoffer = a.reoffer(Reoffer::Camera(true)).unwrap();
    assert!(a.reoffer_pending());
    assert!(format!("{}", a.reoffer(Reoffer::Share(true)).unwrap_err()).contains("still waiting"));
    let answer = b.answer_reoffer(&reoffer).unwrap();
    assert_eq!(
        a.take_reoffer_answer(&answer).unwrap(),
        (Reoffer::Camera(true), true)
    );
    assert!(a.camera_negotiated());
    assert!(!a.reoffer_pending());

    // Sharing on, refused: the answer turns the line down; nothing changes.
    let reoffer = a.reoffer(Reoffer::Share(true)).unwrap();
    let refused = b
        .answer_reoffer(&reoffer)
        .unwrap()
        .replace("a=recvonly", "a=inactive");
    assert_eq!(
        a.take_reoffer_answer(&refused).unwrap(),
        (Reoffer::Share(true), false)
    );
    assert_eq!(a.negotiated_after(Reoffer::Camera(true)), (true, false));
    // Cancelled: no answer is expected any more.
    a.reoffer(Reoffer::Camera(false)).unwrap();
    a.cancel_reoffer();
    assert!(!a.reoffer_pending());
}

fn material(seed: u8) -> srtp::SrtpKeyingMaterial {
    srtp::SrtpKeyingMaterial {
        master_key: std::array::from_fn(|i| seed.wrapping_add(i as u8)),
        master_salt: std::array::from_fn(|i| seed.wrapping_mul(7).wrapping_add(i as u8)),
        tag: 1,
    }
}

/// The receive loop's world: its socket, what it reports, and a peer.
struct Rx {
    peer: Arc<UdpSocket>,
    to: SocketAddr,
    /// The peer's SRTP (its keys are the loop's remote ones).
    peer_srtp: srtp::SrtpStreams,
    dtls_rx: std_mpsc::Receiver<Vec<u8>>,
    peer_rx: mpsc::Receiver<SocketAddr>,
    stats: Arc<Mutex<WebRtcStats>>,
    speaker: std_mpsc::Receiver<Vec<[i16; 2]>>,
    held: Arc<AtomicBool>,
    pending: ice::PendingChecks,
    /// The loop's ICE passwords (ours, the peer's), made up at run time.
    local_pwd: String,
    remote_pwd: String,
    twcc: (
        Arc<std::sync::Mutex<super::super::twcc::Recorder>>,
        Arc<std::sync::atomic::AtomicU32>,
    ),
    speakers: Arc<std::sync::Mutex<super::super::active_speakers::Tracker>>,
    #[cfg(feature = "video")]
    video: VideoStream,
    #[cfg(feature = "video")]
    keyframe: Arc<AtomicBool>,
    task: tokio::task::JoinHandle<()>,
}

const OUR_AUDIO: u32 = 0xA0D1;
#[cfg(feature = "video")]
const OUR_VIDEO: u32 = 0xF1DE;
const PEER_SSRC: u32 = 0x5EE5;

async fn start_rx() -> Rx {
    let socket = Arc::new(UdpSocket::bind("127.0.0.1:0").await.unwrap());
    let peer = Arc::new(UdpSocket::bind("127.0.0.1:0").await.unwrap());
    let to = socket.local_addr().unwrap();
    let (local_pwd, remote_pwd) = (
        uuid::Uuid::new_v4().simple().to_string(),
        uuid::Uuid::new_v4().simple().to_string(),
    );
    let (ours, theirs) = (material(1), material(2));
    let srtp = Arc::new(Mutex::new(Some(
        srtp::SrtpStreams::new(&ours, &theirs).unwrap(),
    )));
    let (dtls_tx, dtls_rx) = std_mpsc::sync_channel(8);
    let (peer_tx, peer_rx) = mpsc::channel(8);
    let (spk_tx, speaker) = std_mpsc::sync_channel(64);
    let stats = Arc::new(Mutex::new(WebRtcStats::default()));
    let held = Arc::new(AtomicBool::new(false));
    let pending = ice::PendingChecks::default();
    let twcc = (
        Arc::new(std::sync::Mutex::new(super::super::twcc::Recorder::new())),
        Arc::new(std::sync::atomic::AtomicU32::new(0)),
    );
    let speakers: Arc<std::sync::Mutex<super::super::active_speakers::Tracker>> = Arc::default();
    #[cfg(feature = "video")]
    let video = VideoStream {
        pt: Arc::new(std::sync::atomic::AtomicU8::new(PT_H264_OFFER)),
        rx: Arc::new(super::super::webrtc_video::VideoReceiver::start("test-rx")),
        ssrc: Arc::new(std::sync::atomic::AtomicU32::new(0)),
        range: None,
    };
    #[cfg(feature = "video")]
    let keyframe = Arc::new(AtomicBool::new(false));
    #[cfg(feature = "video")]
    let slot: KeyframeSlot = Arc::new(std::sync::Mutex::new(Some(keyframe.clone())));
    let task = tokio::spawn(recv_loop(RecvCtx {
        health: Default::default(),
        socket,
        local_pwd: local_pwd.clone(),
        remote_pwd: remote_pwd.clone(),
        pending: pending.clone(),
        remote: Arc::new(Mutex::new(Some(peer.local_addr().unwrap()))),
        remote_ufrag: "them".into(),
        dtls_tx,
        peer_tx,
        srtp,
        stats: stats.clone(),
        spk_tx: Some(spk_tx),
        opus_pt: None,
        much_pt: Arc::new(std::sync::atomic::AtomicU8::new(0)),
        audio_ssrc: OUR_AUDIO,
        audio_clock: 8_000,
        held: held.clone(),
        twcc: Some(twcc.clone()),
        bwe: Some(super::super::send_bwe::shared()),
        speakers: Some(speakers.clone()),
        #[cfg(feature = "video")]
        video: vec![video.clone()],
        #[cfg(feature = "video")]
        keyframe_req: vec![(OUR_VIDEO, slot)],
    }));
    Rx {
        peer,
        to,
        peer_srtp: srtp::SrtpStreams::new(&theirs, &ours).unwrap(),
        dtls_rx,
        peer_rx,
        stats,
        speaker,
        held,
        pending,
        local_pwd,
        remote_pwd,
        twcc,
        speakers,
        #[cfg(feature = "video")]
        video,
        #[cfg(feature = "video")]
        keyframe,
        task,
    }
}

impl Rx {
    async fn send(&self, data: &[u8]) {
        self.peer.send_to(data, self.to).await.unwrap();
    }

    async fn rtp(&mut self, pt: u8, seq: u16, payload: &[u8]) {
        let p = rtp::encode(pt, seq, u32::from(seq) * 160, PEER_SSRC, payload);
        let sealed = self.peer_srtp.protect(&p).unwrap();
        self.send(&sealed).await;
    }

    async fn stats_when(&self, done: impl Fn(&WebRtcStats) -> bool) -> WebRtcStats {
        for _ in 0..250 {
            let s = *self.stats.lock().await;
            if done(&s) {
                return s;
            }
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
        panic!("timed out: {:?}", *self.stats.lock().await);
    }
}

/// The next item on a std channel (up to five seconds), letting the
/// runtime's tasks run meanwhile.
async fn poll<T>(rx: &std_mpsc::Receiver<T>) -> T {
    for _ in 0..500 {
        if let Ok(v) = rx.try_recv() {
            return v;
        }
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    panic!("nothing arrived");
}

/// An RTCP receiver report (from `from`) with one block on `ssrc`.
fn receiver_report(from: u32, ssrc: u32, fraction: u8, lost: u32, jitter: u32) -> Vec<u8> {
    let mut p = vec![0x81, 201, 0, 7];
    p.extend_from_slice(&from.to_be_bytes());
    p.extend_from_slice(&ssrc.to_be_bytes());
    p.push(fraction);
    p.extend_from_slice(&lost.to_be_bytes()[1..]);
    p.extend_from_slice(&1234u32.to_be_bytes());
    p.extend_from_slice(&jitter.to_be_bytes());
    p.extend_from_slice(&0xAABBCCDDu32.to_be_bytes()); // LSR
    p.extend_from_slice(&0x10u32.to_be_bytes()); // DLSR
    p
}

#[tokio::test]
async fn the_receive_loop_demultiplexes_stun_dtls_rtcp_and_rtp() {
    let mut rx = start_rx().await;
    let peer_addr = rx.peer.local_addr().unwrap();
    let mut buf = [0u8; 1500];

    // A check signed with our password from the peer's ufrag is answered
    // and names its path; an unsigned one is neither.
    rx.send(&ice::build_stun_binding_request(&[1; 12])).await;
    let check =
        ice::build_ice_binding_request(&[2; 12], "local:them", rx.local_pwd.as_bytes(), 1, true, 9);
    rx.send(&check).await;
    let (n, _) = tokio::time::timeout(Duration::from_secs(5), rx.peer.recv_from(&mut buf))
        .await
        .unwrap()
        .unwrap();
    assert_eq!(ice::get_transaction_id(&buf[..n]), Some([2; 12]));
    let path = tokio::time::timeout(Duration::from_secs(5), rx.peer_rx.recv())
        .await
        .unwrap();
    assert_eq!(path, Some(peer_addr));
    // An answer to one of our checks, signed by the peer, names a path
    // too (here from another socket of the peer's).
    let other = UdpSocket::bind("127.0.0.1:0").await.unwrap();
    rx.pending.sent([3; 12]);
    let answer = ice::build_binding_response(&[3; 12], rx.to, Some(rx.remote_pwd.as_bytes()));
    other.send_to(&answer, rx.to).await.unwrap();
    let path = tokio::time::timeout(Duration::from_secs(5), rx.peer_rx.recv())
        .await
        .unwrap();
    assert_eq!(path, Some(other.local_addr().unwrap()));

    // DTLS from an address ICE never checked is dropped...
    let stranger = UdpSocket::bind("127.0.0.1:0").await.unwrap();
    stranger
        .send_to(&[21, 254, 253, 9, 9], rx.to)
        .await
        .unwrap();
    // ...while DTLS records on a checked path go to the handshake (the
    // peer's own address, and the other path that answered).
    rx.send(&[22, 254, 253, 0, 1]).await;
    let rec = poll(&rx.dtls_rx).await;
    assert_eq!(rec, vec![22, 254, 253, 0, 1]);
    other.send_to(&[22, 254, 253, 0, 2], rx.to).await.unwrap();
    let rec = poll(&rx.dtls_rx).await;
    assert_eq!(rec, vec![22, 254, 253, 0, 2]);
    stranger
        .send_to(&[21, 254, 253, 9, 9], rx.to)
        .await
        .unwrap();
    tokio::time::sleep(Duration::from_millis(100)).await;
    assert!(rx.dtls_rx.try_recv().is_err(), "off-path DTLS was dropped");

    // A receiver report on our audio: the loss and jitter the peer saw.
    let rr = receiver_report(PEER_SSRC, OUR_AUDIO, 64, 3, 80);
    let sealed = rx.peer_srtp.protect_rtcp(&rr).unwrap();
    rx.send(&sealed).await;
    let s = rx.stats_when(|s| s.remote_loss.is_some()).await;
    assert_eq!(s.remote_loss, Some(0.25));
    assert_eq!(s.remote_jitter, Some(0.01));

    // A keyframe request (PLI) on our camera raises its flag.
    #[cfg(feature = "video")]
    {
        let pli = super::super::webrtc_video::pli(PEER_SSRC, OUR_VIDEO);
        let sealed = rx.peer_srtp.protect_rtcp(&pli).unwrap();
        rx.send(&sealed).await;
        for _ in 0..250 {
            if rx.keyframe.load(Ordering::Relaxed) {
                break;
            }
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
        assert!(rx.keyframe.load(Ordering::Relaxed));
    }

    // RTP that doesn't decrypt is counted as such.
    let mut forged = rtp::encode(0, 1, 160, PEER_SSRC, &[0xFF; 160]);
    forged.extend_from_slice(&[0; 10]);
    rx.send(&forged).await;
    rx.stats_when(|s| s.packets_undecryptable == 1).await;

    // PCMU audio plays (upsampled to the call rate, in stereo; the first
    // frame is short by the 48-tap filter's history, 47 samples).
    rx.rtp(0, 10, &[0x80; 160]).await;
    let played = poll(&rx.speaker).await;
    assert_eq!(played.len(), super::super::audio_codec::FRAME - 47);
    let s = rx.stats_when(|s| s.packets_received == 1).await;
    assert_eq!(s.audio_samples_received, played.len() as u64);

    // Held: counted, not played.
    rx.held.store(true, Ordering::Relaxed);
    rx.rtp(0, 11, &[0x80; 160]).await;
    rx.stats_when(|s| s.packets_received == 2).await;
    assert!(rx.speaker.try_recv().is_err());
    rx.held.store(false, Ordering::Relaxed);

    // A payload type nothing receives is counted and dropped.
    rx.rtp(96, 12, &[1, 2, 3]).await;
    rx.stats_when(|s| s.packets_received == 3).await;
    assert!(rx.speaker.try_recv().is_err());

    // Video of the camera's payload type reaches its receiver (and names
    // the peer's SSRC for keyframe requests).
    #[cfg(feature = "video")]
    {
        rx.rtp(PT_H264_OFFER, 13, &[0x65, 0x88, 0x84]).await;
        rx.stats_when(|s| s.packets_received == 4).await;
        assert_eq!(rx.video.ssrc.load(Ordering::Relaxed), PEER_SSRC);
    }
    rx.task.abort();
}

#[tokio::test]
async fn the_receive_loop_records_meeting_arrivals_and_speakers() {
    let mut rx = start_rx().await;
    // A mixed audio packet naming its speakers (CSRCs) with a transport-
    // wide sequence number, from the peer ICE chose.
    let id = super::super::twcc::extension_id();
    let mut p = rtp::encode_with_extensions(
        0,
        20,
        3200,
        PEER_SSRC,
        &[(id, &[0u8, 42][..])],
        &[0xFF; 160],
    );
    // Two CSRCs: CC=2, inserted after the fixed header.
    p[0] |= 2;
    let tail = p.split_off(12);
    p.extend_from_slice(&7u32.to_be_bytes());
    p.extend_from_slice(&9u32.to_be_bytes());
    p.extend_from_slice(&tail);
    let sealed = rx.peer_srtp.protect(&p).unwrap();
    rx.send(&sealed).await;
    poll(&rx.speaker).await;
    let now = std::time::Instant::now();
    assert_eq!(rx.speakers.lock().unwrap().changed(now), Some(vec![7, 9]));
    assert_eq!(rx.twcc.1.load(Ordering::Relaxed), PEER_SSRC);
    assert!(rx.twcc.0.lock().unwrap().feedback(1, PEER_SSRC).is_some());
    rx.task.abort();
}

/// The send loop's world: a peer reading what it sends.
struct Tx {
    peer: UdpSocket,
    peer_srtp: srtp::SrtpStreams,
    mic: std_mpsc::Sender<Vec<i16>>,
    dtmf: mpsc::UnboundedSender<u8>,
    muted: Arc<AtomicBool>,
    held: Arc<AtomicBool>,
    stats: Arc<Mutex<WebRtcStats>>,
    task: tokio::task::JoinHandle<()>,
}

async fn start_tx(bwe: bool) -> Tx {
    let socket = Arc::new(UdpSocket::bind("127.0.0.1:0").await.unwrap());
    let peer = UdpSocket::bind("127.0.0.1:0").await.unwrap();
    let (ours, theirs) = (material(3), material(4));
    let (mic, mic_rx) = std_mpsc::channel();
    let (dtmf, dtmf_rx) = mpsc::unbounded_channel();
    let muted = Arc::new(AtomicBool::new(false));
    let held = Arc::new(AtomicBool::new(false));
    let stats = Arc::new(Mutex::new(WebRtcStats::default()));
    let task = tokio::spawn(send_loop(SendCtx {
        socket,
        remote: Arc::new(Mutex::new(Some(peer.local_addr().unwrap()))),
        srtp: Arc::new(Mutex::new(Some(
            srtp::SrtpStreams::new(&ours, &theirs).unwrap(),
        ))),
        ssrc: OUR_AUDIO,
        stats: stats.clone(),
        mic_rx: Some(mic_rx),
        muted: muted.clone(),
        held: held.clone(),
        dtmf: Some((101, dtmf_rx)),
        encoder: super::super::audio_codec::Encoder::new(super::super::audio_codec::Codec::Pcmu),
        bwe: bwe.then(super::super::send_bwe::shared),
    }));
    Tx {
        peer,
        peer_srtp: srtp::SrtpStreams::new(&theirs, &ours).unwrap(),
        mic,
        dtmf,
        muted,
        held,
        stats,
        task,
    }
}

impl Tx {
    /// The next RTP packet (RTCP is skipped and returned apart).
    async fn next(&mut self) -> (rtp::RtpPacket, Vec<Vec<u8>>) {
        let mut rtcp = Vec::new();
        let mut buf = [0u8; 1500];
        loop {
            let (n, _) =
                tokio::time::timeout(Duration::from_secs(5), self.peer.recv_from(&mut buf))
                    .await
                    .unwrap()
                    .unwrap();
            let data = &buf[..n];
            if (72..=78).contains(&(data[1] & 0x7f)) {
                rtcp.push(self.peer_srtp.unprotect_rtcp(data).unwrap());
                continue;
            }
            let plain = self.peer_srtp.unprotect(data).unwrap();
            return (rtp::decode(&plain).unwrap(), rtcp);
        }
    }
}

#[tokio::test]
async fn the_send_loop_sends_pcmu_and_dial_pad_tones_by_rfc4733() {
    let mut tx = start_tx(false).await;
    // Silence first (no frame yet).
    let (first, _) = tx.next().await;
    assert_eq!(first.payload_type, 0);
    assert_eq!(first.ssrc, OUR_AUDIO);
    assert_eq!(first.payload, vec![0xFF; 160]);

    // A tone: 8 growing packets on one timestamp (the first marked), the
    // last 3 flagged end.
    tx.dtmf.send(dtmf_event('5').unwrap()).unwrap();
    let mut tone = Vec::new();
    while tone.len() < 10 {
        let (p, _) = tx.next().await;
        if p.payload_type == 101 {
            tone.push(p);
        } else {
            assert!(tone.is_empty(), "audio in the middle of a tone");
        }
    }
    assert!(tone[0].marker);
    assert!(tone[1..].iter().all(|p| !p.marker));
    assert!(tone.iter().all(|p| p.timestamp == tone[0].timestamp));
    assert!(tone.iter().all(|p| p.payload[0] == 5));
    let ends: Vec<bool> = tone.iter().map(|p| p.payload[1] & 0x80 != 0).collect();
    assert_eq!(
        ends,
        [
            false, false, false, false, false, false, false, true, true, true
        ]
    );
    let durations: Vec<u16> = tone
        .iter()
        .map(|p| u16::from_be_bytes([p.payload[2], p.payload[3]]))
        .collect();
    assert_eq!(durations[0], 160);
    assert_eq!(durations[7], 8 * 160);
    assert_eq!(durations[9], 8 * 160);
    // Audio resumes after it, numbered on.
    let (after, _) = tx.next().await;
    assert_eq!(after.payload_type, 0);
    assert_eq!(
        after.sequence_number,
        tone[9].sequence_number.wrapping_add(1)
    );

    // A microphone frame goes out as PCMU (downsampled from the call
    // rate); muted or held, silence goes out instead.
    let loud = vec![6000i16; super::super::audio_codec::FRAME];
    let mut voiced = false;
    for _ in 0..50 {
        tx.mic.send(loud.clone()).unwrap();
        let (p, _) = tx.next().await;
        if p.payload.iter().any(|&b| b != 0xFF) {
            voiced = true;
            break;
        }
    }
    assert!(voiced, "the microphone never went out");
    for flag in [tx.muted.clone(), tx.held.clone()] {
        flag.store(true, Ordering::Relaxed);
        // Packets already on their way may still carry the tone.
        let mut silent = 0;
        for _ in 0..20 {
            tx.mic.send(loud.clone()).unwrap();
            let (p, _) = tx.next().await;
            if p.payload == vec![0xFF; 160] {
                silent += 1;
            }
        }
        assert!(silent >= 15, "{silent}");
        flag.store(false, Ordering::Relaxed);
    }
    let s = *tx.stats.lock().await;
    assert!(s.packets_sent >= 40);
    assert!(s.audio_bytes_sent >= 30 * 160);
    tx.task.abort();
}

#[tokio::test(start_paused = true)]
async fn the_send_loop_reports_every_250_packets_and_stamps_meeting_packets() {
    let mut tx = start_tx(true).await;
    let mut reports = Vec::new();
    let mut extended = 0;
    for _ in 0..260 {
        let (p, rtcp) = tx.next().await;
        if p.extension {
            extended += 1;
        }
        reports.extend(rtcp);
    }
    // Meeting packets carry the transport-wide sequence extension.
    assert!(extended >= 250, "{extended}");
    // A sender report on our audio (RTCP SR, pt 200).
    let sr = reports
        .iter()
        .find(|r| r[1] == 200)
        .expect("a sender report");
    assert_eq!(u32::from_be_bytes([sr[4], sr[5], sr[6], sr[7]]), OUR_AUDIO);
    tx.task.abort();
}

#[test]
fn report_blocks_are_found_in_compound_rtcp() {
    // A sender report (no blocks), then a receiver report with two.
    let mut sr = vec![0x80, 200, 0, 6];
    sr.extend_from_slice(&[0; 24]);
    let mut rr = receiver_report(1, 50, 10, 2, 99);
    rr[0] = 0x82;
    rr[3] = 13;
    let mut second = Vec::new();
    second.extend_from_slice(&60u32.to_be_bytes());
    second.extend_from_slice(&[20, 0, 0, 5]);
    second.extend_from_slice(&[0, 0, 0, 7]);
    second.extend_from_slice(&[0, 0, 0, 8]);
    second.extend_from_slice(&[0, 0, 0, 9]);
    second.extend_from_slice(&[0, 0, 0, 10]);
    rr.extend_from_slice(&second);
    // An SDES chunk in between is skipped.
    let sdes = vec![0x81, 202, 0, 1, 0, 0, 0, 1];
    let compound: Vec<u8> = [sr, sdes, rr].concat();
    assert_eq!(report_block(&compound, 50), Some((10, 2, 1234, 99)));
    assert_eq!(report_block(&compound, 60), Some((20, 5, 7, 8)));
    assert_eq!(report_block(&compound, 70), None);
    assert_eq!(
        report_timings(&compound),
        vec![(50, 0xAABBCCDD, 0x10), (60, 9, 10)]
    );
    // A block cut short ends the search.
    assert_eq!(report_block(&compound[..compound.len() - 4], 60), None);
    assert_eq!(report_timings(&[0x81, 201, 0, 7, 0, 0, 0, 1]), vec![]);
}

#[test]
fn tones_end_with_three_end_packets() {
    let t = |sent| Tone {
        event: 3,
        start_ts: 0,
        sent,
    };
    assert_eq!(
        tone_packet(&t(0), 160),
        Some((true, dtmf_payload(3, false, 160)))
    );
    assert_eq!(
        tone_packet(&t(7), 160),
        Some((false, dtmf_payload(3, true, 1280)))
    );
    assert_eq!(
        tone_packet(&t(9), 160),
        Some((false, dtmf_payload(3, true, 1280)))
    );
    assert_eq!(tone_packet(&t(10), 160), None);
    // Long steps saturate the 16-bit duration.
    assert_eq!(tone_packet(&t(7), 9000).unwrap().1[2..], [0xFF, 0xFF]);
}

#[cfg(feature = "video")]
#[tokio::test]
async fn forwarded_video_is_sealed_sent_and_reported_each_second() {
    let socket = Arc::new(UdpSocket::bind("127.0.0.1:0").await.unwrap());
    let peer = UdpSocket::bind("127.0.0.1:0").await.unwrap();
    let (ours, theirs) = (material(5), material(6));
    let srtp = Arc::new(Mutex::new(Some(
        srtp::SrtpStreams::new(&ours, &theirs).unwrap(),
    )));
    let mut peer_srtp = srtp::SrtpStreams::new(&theirs, &ours).unwrap();
    let (tx, rx) = tokio::sync::mpsc::unbounded_channel();
    let fwd = tokio::spawn(forward_video(
        rx,
        socket,
        peer.local_addr().unwrap(),
        srtp,
        super::super::call_health::Kind::VideoSend,
        OUR_VIDEO,
        Some(super::super::send_bwe::shared()),
    ));
    let mut buf = [0u8; 1500];
    let mut got_rtp = 0;
    let mut got_sr = false;
    let started = std::time::Instant::now();
    while !(got_rtp >= 2 && got_sr) && started.elapsed() < Duration::from_secs(5) {
        tx.send(rtp::encode(
            PT_H264_OFFER,
            got_rtp,
            90_000,
            OUR_VIDEO,
            &[0x65; 50],
        ))
        .unwrap();
        let Ok(Ok((n, _))) =
            tokio::time::timeout(Duration::from_millis(300), peer.recv_from(&mut buf)).await
        else {
            continue;
        };
        let data = &buf[..n];
        if data[1] == 200 {
            let sr = peer_srtp.unprotect_rtcp(data).unwrap();
            assert_eq!(u32::from_be_bytes([sr[4], sr[5], sr[6], sr[7]]), OUR_VIDEO);
            got_sr = true;
        } else {
            let p = rtp::decode(&peer_srtp.unprotect(data).unwrap()).unwrap();
            assert_eq!(p.ssrc, OUR_VIDEO);
            // The meeting's sequence extension went on.
            assert!(p.extension);
            got_rtp += 1;
        }
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
    assert!(got_rtp >= 2 && got_sr, "rtp {got_rtp}, sr {got_sr}");
    drop(tx);
    // The sender ended: so does the forwarder.
    tokio::time::timeout(Duration::from_secs(5), fwd)
        .await
        .unwrap()
        .unwrap();
}
