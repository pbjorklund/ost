//! Our first share in a 1:1 call answered without a sharing line (Teams
//! desktop 26334's own calls, TASK-0523): the line we add goes into our
//! re-offer, and once the answer takes it, it's ours in what later
//! re-offers are answered from.

use super::session_tests::{call, local};
use super::*;

/// `sdp` without its `mid` line (and the mid out of BUNDLE).
fn without_line(sdp: &str, mid: &str) -> String {
    let section = section_with_mid(sdp, mid).unwrap();
    sdp.replace(section, "")
        .replace("a=group:BUNDLE 0 1 2 3", "a=group:BUNDLE 0 1 3")
}

/// The other side's answer to `offer`, receiving on the line `mid`.
fn receiving(offer: &str, mid: &str) -> String {
    let line = section_with_mid(offer, mid).unwrap();
    let answered = line
        .replace("a=sendonly", "a=recvonly")
        .replace("a=setup:actpass", "a=setup:active");
    offer.replace(line, &answered)
}

#[tokio::test]
async fn our_added_sharing_line_is_ours_once_the_answer_takes_it() {
    let (la, lb) = (local(21, true).await, local(22, true).await);
    let offer_sdp = without_line(&la.offer_sdp_with_video(), SHARE_MID);
    let parsed = WebRtcOffer::parse(&offer_sdp).unwrap();
    let answer_sdp = lb.answer_sdp_with(&parsed, true);
    let (_a, b) = call(la, lb, &offer_sdp, &answer_sdp).await;
    assert!(b.added_share_line.lock().unwrap().is_some());
    // Nothing waits for an answer yet.
    assert!(format!("{}", b.take_reoffer_answer(&answer_sdp).unwrap_err()).contains("No re-offer"));

    // Our share: the re-offer carries the added line, sending.
    let reoffer = b.reoffer(Reoffer::Share(true)).unwrap();
    let ours = section_with_mid(&reoffer, ADDED_SHARE_MID).expect("the added line");
    assert!(ours.lines().any(|l| l.trim_end() == "a=sendonly"), "{ours}");
    assert!(
        !b.local_sdp.lock().unwrap().0.contains("a=mid:ost_share"),
        "not ours until answered"
    );
    // Taken: it's in our own description now, with our DTLS role.
    let answer = receiving(&reoffer, ADDED_SHARE_MID);
    assert_eq!(
        b.take_reoffer_answer(&answer).unwrap(),
        (Reoffer::Share(true), true)
    );
    assert!(b.added_share_line.lock().unwrap().is_none());
    let local = b.local_sdp.lock().unwrap().0.clone();
    let line = section_with_mid(&local, ADDED_SHARE_MID).expect("ours now");
    assert!(!line.contains("a=setup:actpass"), "{line}");
    assert_eq!(b.negotiated_after(Reoffer::Share(false)), (false, false));
}
