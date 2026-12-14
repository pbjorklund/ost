//! Why an invitation failed, through Teams' tables as transcribed:
//! `NM(code, subCode)` to a terminated reason, then
//! `getParticipantReasonFromTerminatedReason` to the roster's reason.
//! A change to either table shows here.

use super::*;

/// An add-participant failure for `8:orgid:ann` with `end` as her
/// transaction's end.
fn failed_with(end: Value) -> Value {
    json!({ "callAgentPath": "conversation/addParticipantFailure/", "body": {
        "participantInfos": [{ "participant": { "id": "8:orgid:ann" }, "transactionEnd": end }] } })
}

#[test]
fn a_success_code_reads_by_its_subcode() {
    assert_eq!(terminated_reason(0, Some(5000)), 44);
    assert_eq!(terminated_reason(0, Some(5300)), 44);
    assert_eq!(terminated_reason(0, Some(5854)), 55);
    assert_eq!(terminated_reason(0, Some(5855)), 56);
    assert_eq!(terminated_reason(0, Some(1)), 1);
    assert_eq!(terminated_reason(0, None), 1);
}

#[test]
fn a_call_controller_subcode_has_its_own_reason() {
    for (sub, reason) in [
        (9401, 33),
        (9422, 33),
        (6102, 1),
        (6423, 14),
        (9402, 14),
        (9432, 14),
        (6519, 3),
        (9403, 15),
        (9410, 36),
        (9411, 37),
        (1000, 2),
        (9407, 17),
        (13430, 18),
        (6009, 19),
        (10484, 19),
        (10604, 19),
        (10404, 19),
        (10420, 19),
        (10403, 20),
        (17401, 20),
        (10408, 9),
        (10486, 11),
        (10600, 11),
        (10686, 11),
        (10487, 21),
        (10500, 3),
        (10504, 3),
        (10480, 22),
        (10482, 22),
        (10603, 10),
        (13406, 23),
        (13416, 23),
        (12345, 0),
    ] {
        // The code doesn't matter in that range.
        assert_eq!(terminated_reason(480, Some(200_000 + sub)), reason, "{sub}");
    }
}

#[test]
fn a_media_subcode_reads_by_its_code() {
    for (code, reason) in [(500, 39), (403, 41), (404, 42), (480, 40), (488, 43)] {
        assert_eq!(terminated_reason(code, Some(400_123)), reason, "{code}");
    }
}

#[test]
fn other_codes_read_with_or_without_their_subcode() {
    for (code, sub, reason) in [
        (403, Some(10005), 64),
        (403, Some(5448), 62),
        (403, Some(5723), 66),
        (403, Some(5354), 67),
        (403, Some(5810), 68),
        (403, Some(10193), 70),
        (403, Some(5724), 71),
        (403, Some(1), 8),
        (403, None, 8),
        (412, Some(5204), 63),
        (412, None, 65),
        (503, Some(800_100), 69),
        (503, None, 48),
        (500, Some(7), 7),
        (413, Some(5807), 73),
        (413, None, 59),
        (487, None, 12),
        (603, None, 10),
        (480, None, 2),
        (408, None, 6),
        (450, None, 30),
        (302, None, 75),
        (404, None, 24),
        (481, None, 46),
        (406, None, 5),
        (400, None, 5),
        (410, None, 4),
        (580, None, 4),
        (490, None, 3),
        (496, None, 31),
        (498, None, 25),
        (451, None, 27),
        (452, None, 28),
        (495, None, 29),
        (409, None, 7),
        (491, None, 7),
        (470, None, 7),
        (488, None, 26),
        (497, None, 32),
        // Anything else is its own code.
        (999, None, 999),
    ] {
        assert_eq!(terminated_reason(code, sub), reason, "{code} {sub:?}");
    }
}

#[test]
fn each_terminated_reason_has_the_rosters_reason() {
    for (terminated, participant) in [
        (1, 0),
        (9, 2),
        (10, 3),
        (2, 4),
        (24, 8),
        (3, 9),
        (4, 10),
        (14, 12),
        (0, 11),
        (15, 13),
        (16, 14),
        (17, 15),
        (18, 16),
        (19, 17),
        (20, 18),
        (11, 19),
        (21, 20),
        (22, 21),
        (23, 22),
        (33, 25),
        (36, 26),
        (37, 27),
        (41, 30),
        (39, 28),
        (42, 31),
        (40, 29),
        (43, 32),
        (44, 33),
        (45, 34),
        (46, 35),
        (47, 36),
        (48, 37),
        (49, 38),
        (50, 39),
        (51, 40),
        (52, 41),
        (54, 42),
        (55, 44),
        (56, 45),
        (12, 23),
        (59, 46),
        (73, 59),
        (61, 47),
        (60, 48),
        (62, 49),
        (63, 50),
        (64, 5),
        (65, 51),
        (8, 52),
        // Unknown: Teams' "Other".
        (99, 11),
    ] {
        assert_eq!(
            participant_state_reason(terminated),
            participant,
            "{terminated}"
        );
    }
}

#[test]
fn a_controller_failure_stands_for_its_controllers_result() {
    // An auto attendant's (581) and a voice app's (586) controller results
    // count, as the call controller's (580) does.
    for (code, inner) in [
        (581, "atcControllerTransactionEnd"),
        (586, "cvaControllerTransactionEnd"),
    ] {
        let mut end = json!({ "code": code, "subCode": 1 });
        end[inner] = json!({ "code": 603 });
        assert_eq!(
            invite_failure_reason(&failed_with(end), "8:orgid:ann"),
            Some("declined"),
            "{code}"
        );
    }
    // Without the controller's result, the failure itself reads (580
    // alone: not a reason the roster shows).
    assert_eq!(
        invite_failure_reason(&failed_with(json!({ "code": 580 })), "8:orgid:ann"),
        None
    );
    // A controller result that isn't an object isn't taken either.
    assert_eq!(
        invite_failure_reason(
            &failed_with(json!({ "code": 580, "callControllerTransactionEnd": "603" })),
            "8:orgid:ann"
        ),
        None
    );
}

#[test]
fn a_decline_or_no_answer_by_subcode_shows() {
    // Busy everywhere (10486): not a reason the roster shows; not
    // reachable (201000): "No response".
    assert_eq!(
        invite_failure_reason(
            &failed_with(json!({ "code": 486, "subCode": 210486 })),
            "8:orgid:ann"
        ),
        None
    );
    assert_eq!(
        invite_failure_reason(
            &failed_with(json!({ "code": 480, "subCode": 201000 })),
            "8:orgid:ann"
        ),
        Some("noResponse")
    );
    // A media failure (a subcode in the 400000s) isn't the callee's
    // answer: nothing shown, whatever its code.
    assert_eq!(
        invite_failure_reason(
            &failed_with(json!({ "code": 480, "subCode": 400_001 })),
            "8:orgid:ann"
        ),
        None
    );
    // Someone else's failure, or none for her: nothing.
    assert_eq!(
        invite_failure_reason(&failed_with(json!({ "code": 603 })), "8:orgid:bob"),
        None
    );
    assert_eq!(invite_failure_reason(&json!({}), "8:orgid:ann"), None);
}
