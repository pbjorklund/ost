//! The recording notice in each case Teams words differently: who started
//! what, the AI sentence, and the agreement line.

use super::*;
use crate::calling::roster::Processing;

const ME: &str = "8:orgid:me";
const ANN: &str = "8:orgid:ann";
const BOB: &str = "8:orgid:bob";

fn name(id: &str) -> String {
    match id {
        ANN => "Ann".into(),
        BOB => "Bob".into(),
        _ => String::new(),
    }
}

fn proc(rec: Option<&str>, tr: Option<&str>) -> Processing {
    Processing {
        recording: rec.map(str::to_string),
        transcript: tr.map(str::to_string),
        ..Default::default()
    }
}

fn details(enabled: bool, recap: bool, ai_archive: bool) -> Details {
    Details {
        enabled,
        actively_required: enabled,
        recap,
        ai_archive,
    }
}

fn n(p: Processing, d: Details, c: Consent) -> Notice {
    notice(&p, d, c, ME, name, "https://privacy.example/").unwrap()
}

#[test]
fn who_started_what() {
    let off = details(false, false, false);
    let both_ann = n(proc(Some(ANN), Some(ANN)), off, Consent::None);
    assert_eq!(both_ann.title, "Recording and transcription");
    assert!(
        both_ann.text.starts_with("Started by Ann."),
        "{}",
        both_ann.text
    );
    let two = n(proc(Some(ANN), Some(BOB)), off, Consent::None);
    assert!(
        two.text
            .contains("Ann started recording. Bob started transcription."),
        "{}",
        two.text
    );
    // A starter nobody can name: no initiator sentence.
    let unknown = n(proc(Some(ANN), Some("8:orgid:who")), off, Consent::None);
    assert!(!unknown.text.contains("started"), "{}", unknown.text);
    let rec_only = n(proc(Some(BOB), None), off, Consent::None);
    assert_eq!(rec_only.title, "Recording has started.");
    assert!(rec_only.text.starts_with("Started by Bob."));
    let tr_only = n(proc(None, Some(BOB)), off, Consent::None);
    assert_eq!(tr_only.title, "Transcription has started");
    assert!(tr_only.text.starts_with("Started by Bob."));
    // You started it.
    let mine = n(proc(Some(ME), Some(ME)), off, Consent::None);
    assert!(mine.text.starts_with("Started by You."), "{}", mine.text);
    assert_eq!(
        n(proc(Some(ME), None), off, Consent::None).title,
        "Recording has started"
    );
    assert_eq!(
        n(proc(None, Some(ME)), off, Consent::None).title,
        "Transcription has started"
    );
    // Nameless starters: no sentence.
    let nobody = n(proc(Some(""), None), off, Consent::None);
    assert!(!nobody.text.contains("Started by"), "{}", nobody.text);
}

#[test]
fn the_ai_sentence_and_the_agreement_line() {
    let archive = n(
        proc(Some(ANN), None),
        details(false, true, true),
        Consent::None,
    );
    assert_eq!(archive.title, "Recording and AI");
    assert!(
        archive.text.contains("will create meeting memory"),
        "{}",
        archive.text
    );
    let tr_archive = n(
        proc(None, Some(ANN)),
        details(false, false, true),
        Consent::None,
    );
    assert!(
        tr_archive.text.contains("archive of the meeting"),
        "{}",
        tr_archive.text
    );
    assert_eq!(
        n(
            proc(None, Some(ANN)),
            details(false, true, false),
            Consent::None
        )
        .title,
        "Transcription and AI"
    );
    // Consent off: you tell everyone, or attending is agreeing.
    let off = details(false, false, false);
    assert!(
        n(proc(Some(ME), None), off, Consent::None)
            .text
            .contains("Let everyone know")
    );
    assert!(
        n(proc(Some(ANN), None), off, Consent::None)
            .text
            .contains("By attending this meeting")
    );
    // Consent on: asked of everyone, agreed, or still needed.
    let on = details(true, false, false);
    assert!(
        n(proc(Some(ME), None), on, Consent::None)
            .text
            .contains("We've asked everyone")
    );
    assert!(
        n(proc(Some(ANN), None), on, Consent::Agreed)
            .text
            .contains("You've agreed")
    );
    assert!(
        n(proc(Some(ANN), None), on, Consent::Declined)
            .text
            .contains("You must agree")
    );
    assert!(
        n(proc(Some(ANN), None), on, Consent::None)
            .text
            .ends_with("Privacy policy</a>.")
    );
}
