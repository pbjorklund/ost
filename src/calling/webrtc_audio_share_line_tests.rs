//! A 1:1 call answered without a screen-sharing line (Teams desktop
//! 26334's own calls, TASK-0523), whose re-offer later adds the other
//! side's: turned down outside BUNDLE, else taken in place of the line
//! we'd add, and its next share's SSRCs followed.

use super::session_tests::{call, local};
use super::*;

/// `sdp` without its `mid` line (and the mid out of BUNDLE).
fn without_line(sdp: &str, mid: &str) -> String {
    let section = section_with_mid(sdp, mid).unwrap();
    sdp.replace(section, "")
        .replace("a=group:BUNDLE 0 1 2 3", "a=group:BUNDLE 0 1 3")
}

/// Teams' re-offer of `offer` adding its sharing line `appsharing_3`
/// (send-only, the camera's payload type, `range` its SSRCs), bundled or
/// not.
fn with_teams_share(offer: &str, line: &str, range: &str, bundled: bool) -> String {
    let theirs = retarget_video_section(
        line,
        PT_H264_SHARE_OFFER,
        PT_H264_OFFER,
        "42e01f",
        "appsharing_3",
        "sendonly",
        "actpass",
    );
    let theirs = theirs
        .lines()
        .map(|l| {
            if l.starts_with("a=x-ssrc-range:") {
                format!("a=x-ssrc-range:{range}\r\n")
            } else {
                format!("{l}\r\n")
            }
        })
        .collect::<String>();
    let group = if bundled {
        "a=group:BUNDLE 0 1 3 appsharing_3"
    } else {
        "a=group:BUNDLE 0 1 3"
    };
    format!("{offer}{theirs}").replace("a=group:BUNDLE 0 1 3", group)
}

fn answered_line(answer: &str) -> &str {
    section_with_mid(answer, "appsharing_3").expect("the line is answered")
}

#[tokio::test]
async fn a_sharing_line_teams_adds_later_is_taken_and_followed() {
    let (la, lb) = (local(11, true).await, local(12, true).await);
    let full = la.offer_sdp_with_video();
    let share_line = section_with_mid(&full, SHARE_MID).unwrap().to_string();
    let offer_sdp = without_line(&full, SHARE_MID);
    let parsed = WebRtcOffer::parse(&offer_sdp).unwrap();
    assert!(parsed.video.is_some() && parsed.sharing.is_none());
    let answer_sdp = lb.answer_sdp_with(&parsed, true);
    let (_a, b) = call(la, lb, &offer_sdp, &answer_sdp).await;
    // Ours waits to be added in our first share's re-offer.
    assert!(b.added_share_line.lock().unwrap().is_some());

    // Offered outside BUNDLE: turned down, ours still waiting.
    let unbundled = with_teams_share(&offer_sdp, &share_line, "21026-21125", false);
    let answer = b.answer_reoffer(&unbundled).unwrap();
    assert!(answered_line(&answer).starts_with("m=video 0 "), "{answer}");
    assert!(b.added_share_line.lock().unwrap().is_some());

    // Bundled: taken, answered receiving on Teams' payload type, and ours
    // is now that line.
    let reoffer = with_teams_share(&offer_sdp, &share_line, "21026-21125", true);
    let answer = b.answer_reoffer(&reoffer).unwrap();
    let line = answered_line(&answer);
    assert!(!line.starts_with("m=video 0 "), "{line}");
    assert!(line.lines().any(|l| l.trim_end() == "a=recvonly"), "{line}");
    assert!(
        line.lines()
            .any(|l| l.trim_end() == format!("a=rtpmap:{PT_H264_OFFER} H264/90000")),
        "{line}"
    );
    assert!(
        answer
            .lines()
            .any(|l| l.starts_with("a=group:BUNDLE") && l.contains("appsharing_3")),
        "{answer}"
    );
    assert!(b.added_share_line.lock().unwrap().is_none());
    assert_eq!(b.share_mid().as_deref(), Some("appsharing_3"));
    assert!(b.local_sdp.lock().unwrap().0.contains("a=mid:appsharing_3"));
    let route = |b: &WebRtcAudioSession| {
        b.share_route
            .as_ref()
            .map(|(pt, r)| (pt.load(Ordering::Relaxed), r.load(Ordering::Relaxed)))
    };
    // Its video is told from the camera's by Teams' SSRC range.
    assert_eq!(route(&b), Some((PT_H264_OFFER, pack_range((21026, 21125)))));

    // Teams' next share brings new SSRCs on the same line: followed.
    let next = with_teams_share(&offer_sdp, &share_line, "21126-21225", true);
    b.answer_reoffer(&next).unwrap();
    assert_eq!(route(&b), Some((PT_H264_OFFER, pack_range((21126, 21225)))));
    // The same again changes nothing.
    b.answer_reoffer(&next).unwrap();
    assert_eq!(route(&b), Some((PT_H264_OFFER, pack_range((21126, 21225)))));
}

/// A re-offer naming our own added line's mid isn't Teams' line: ours
/// still waits to be added.
#[tokio::test]
async fn a_line_with_our_own_mid_is_not_taken() {
    let (la, lb) = (local(13, true).await, local(14, true).await);
    let full = la.offer_sdp_with_video();
    let share_line = section_with_mid(&full, SHARE_MID).unwrap().to_string();
    let offer_sdp = without_line(&full, SHARE_MID);
    let parsed = WebRtcOffer::parse(&offer_sdp).unwrap();
    let answer_sdp = lb.answer_sdp_with(&parsed, true);
    let (_a, b) = call(la, lb, &offer_sdp, &answer_sdp).await;
    let ours = with_teams_share(&offer_sdp, &share_line, "7-7", true)
        .replace("appsharing_3", ADDED_SHARE_MID);
    b.answer_reoffer(&ours).unwrap();
    assert!(
        b.added_share_line.lock().unwrap().is_some(),
        "our own line's mid: not taken"
    );
}
