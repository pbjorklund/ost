//! The Settings domain's decisions, apart from its Qt glue
//! (backend_settings.rs), so they're unit-tested.

use serde_json::{Value, json};

use super::{
    call_group_change, delegation_change, forwarding_change, personal_setting_shown,
    ringtone_choice,
};
use teams_cli::api;

/// What a change to one of this device's settings (set_setting) touches
/// besides the saved value.
#[derive(Debug, Default, PartialEq, Eq)]
pub(crate) struct SettingEffects {
    /// The theme (theme_mode).
    pub theme: bool,
    /// The audio devices and their processing.
    pub audio_devices: bool,
    /// A meeting's audio negotiated again (spatial audio, the speaker).
    pub unmixed_audio: bool,
    /// The camera's video effects.
    pub video_effects: bool,
    /// Editor's overrides (editor_settings_changed).
    pub editor: bool,
    /// The translation settings (and the language lists shown with them).
    pub translation: bool,
    /// Start with the system.
    pub autostart: bool,
}

/// The effects of changing `name` (set_setting).
pub(crate) fn setting_effects(name: &str) -> SettingEffects {
    SettingEffects {
        theme: name == "theme",
        audio_devices: [
            "micDevice",
            "speakerDevice",
            "secondaryRinger",
            "autoGainControl",
            "efficiencyMode",
            "ttyMode",
            "spatialAudio",
            "audioDeviceSyncEnabled",
        ]
        .contains(&name),
        unmixed_audio: ["spatialAudio", "speakerDevice"].contains(&name),
        video_effects: [
            "videoBackground",
            "videoBlur",
            "adjustBrightness",
            "softFocus",
            "videoDenoising",
            "greenScreen",
            "greenScreenColor",
        ]
        .contains(&name),
        editor: name == "editorCritiques" || name == "editorAutoCorrect",
        translation: ["translationTarget", "translationMode", "translationKnown"].contains(&name),
        autostart: name == "autoStart",
    }
}

/// settings_json with a change_setting shown at once (before the service
/// answers; the caller puts `before` back if the save fails): `kind` is
/// "personal" (a personal account's own settings), "mt" (the middle tier's:
/// calling, voicemail, delegates, bookings…) or "prop" (user properties).
pub(crate) fn settings_shown(before: &str, kind: &str, name: &str, value: &Value) -> Value {
    let mut all: Value =
        serde_json::from_str(before).unwrap_or_else(|_| json!({ "props": {}, "mt": {} }));
    if kind == "personal" {
        personal_setting_shown(&mut all["personal"], name, value);
    } else if kind == "mt" && name == "ringtone" {
        // Kept with the rest of the calling settings, as Teams reads it.
        let (kind, rname) = ringtone_choice(value);
        let body = api::preferences::ringtone_body_for(
            &all["mt"]["voice"]["ringtoneSettings"],
            &kind,
            &rname,
        );
        all["mt"]["voice"]["ringtoneSettings"] = body;
    } else if kind == "mt" && name == "forwarding" {
        // Teams 26304's call handling for Teams Phone users: the whole
        // callRedirectionSettings, changed as Teams changes it.
        let cur = all["mt"]["voice"]["callRedirectionSettings"].clone();
        let vm = all["mt"]["callingPolicy"]["allowVoicemail"].as_str() != Some("AlwaysDisabled");
        let next = forwarding_change(&cur, value, vm);
        all["mt"]["voice"]["callRedirectionSettings"] = next;
    } else if kind == "mt" && name == "callGroup" {
        let cur = all["mt"]["voice"]["callRedirectionSettings"].clone();
        if let Some(next) = call_group_change(&cur, value) {
            all["mt"]["voice"]["callRedirectionSettings"] = next;
        }
    } else if kind == "mt" && name == "delegate" {
        all["mt"]["delegation"] = delegation_change(&all["mt"]["delegation"], value);
    } else if kind == "mt" && name == "attendant" {
        let base = all["mt"]["attendant"].clone();
        all["mt"]["attendant"] =
            api::preferences::merged(if base.is_object() { base } else { json!({}) }, value);
    } else if kind == "mt" && name == "bookings" {
        // Follow-ups: {op: "load"} reads the booking page; any other value
        // is the page's changed fields, shown at once.
        if value["op"].as_str() != Some("load") {
            let base = all["mt"]["bookings"].clone();
            let mut next = if base.is_object() { base } else { json!({}) };
            for (k, v) in value.as_object().cloned().unwrap_or_default() {
                next[&k] = v;
            }
            all["mt"]["bookings"] = next;
        }
    } else if kind == "mt" && name == "voicemail" {
        // Teams' voicemail mutation sends the whole settings with the
        // change (settings-app $a / bA / rg), and shows them at once.
        let base = all["mt"]["vm"].clone();
        all["mt"]["vm"] =
            api::preferences::merged(if base.is_object() { base } else { json!({}) }, value);
    } else if kind == "mt" {
        all["mt"][name] = value.clone();
    } else if value.is_object() {
        let base = all["props"].get(name).cloned().unwrap_or_else(|| json!({}));
        all["props"][name] = api::preferences::merged(base, value);
    } else {
        all["props"][name] = value.clone();
    }
    all
}

#[cfg(test)]
#[cfg_attr(ost_coverage, coverage(off))]
mod tests {
    use super::*;

    #[test]
    fn effects_by_setting() {
        assert_eq!(setting_effects("somethingElse"), SettingEffects::default());
        assert!(setting_effects("theme").theme);
        let s = setting_effects("speakerDevice");
        assert!(s.audio_devices && s.unmixed_audio && !s.video_effects);
        let s = setting_effects("spatialAudio");
        assert!(s.audio_devices && s.unmixed_audio);
        let s = setting_effects("micDevice");
        assert!(s.audio_devices && !s.unmixed_audio);
        for n in ["videoBackground", "videoBlur", "greenScreenColor"] {
            assert!(setting_effects(n).video_effects, "{n}");
        }
        assert!(setting_effects("editorAutoCorrect").editor);
        assert!(setting_effects("translationKnown").translation);
        assert!(setting_effects("autoStart").autostart);
        assert!(!setting_effects("autoStartMinimized").autostart);
    }

    #[test]
    fn props_shown_merged_or_replaced() {
        let before = json!({ "props": { "a": { "x": 1, "y": 2 } }, "mt": {} }).to_string();
        let v = settings_shown(&before, "prop", "a", &json!({ "y": 3 }));
        assert_eq!(v["props"]["a"]["x"], json!(1));
        assert_eq!(v["props"]["a"]["y"], json!(3));
        let v = settings_shown(&before, "prop", "b", &json!("on"));
        assert_eq!(v["props"]["b"], json!("on"));
        // Unreadable settings start from empty sections.
        let v = settings_shown("", "prop", "c", &json!(true));
        assert_eq!(v, json!({ "props": { "c": true }, "mt": {} }));
    }

    #[test]
    fn middle_tier_shown() {
        let before =
            json!({ "props": {}, "mt": { "vm": { "a": 1 }, "bookings": { "p": 1 } } }).to_string();
        let v = settings_shown(&before, "mt", "voicemail", &json!({ "b": 2 }));
        assert_eq!(v["mt"]["vm"]["a"], json!(1));
        assert_eq!(v["mt"]["vm"]["b"], json!(2));
        let v = settings_shown(&before, "mt", "bookings", &json!({ "q": 2 }));
        assert_eq!(v["mt"]["bookings"], json!({ "p": 1, "q": 2 }));
        // Loading the booking page changes nothing shown.
        let v = settings_shown(&before, "mt", "bookings", &json!({ "op": "load" }));
        assert_eq!(v["mt"]["bookings"], json!({ "p": 1 }));
        let v = settings_shown(&before, "mt", "attendant", &json!({ "on": true }));
        assert_eq!(v["mt"]["attendant"], json!({ "on": true }));
        let v = settings_shown(&before, "mt", "other", &json!(5));
        assert_eq!(v["mt"]["other"], json!(5));
    }

    /// The calling settings Teams edits as a whole (ringtones, call
    /// forwarding, the call group, delegates) and a personal account's own
    /// settings are shown changed at once, each through its own rule.
    #[test]
    fn calling_and_personal_settings_shown() {
        use teams_cli::api::call_forwarding as cf;
        let rules = json!({"callForwardingSettings": {"isEnabled": false}});
        let before = json!({
            "props": {},
            "mt": {
                "voice": {
                    "ringtoneSettings": {"assignments": {"ringToneAssignments": [
                        {"type": "Regular", "value": "Pluck", "associatedEntityId": ""}]}},
                    "callRedirectionSettings": rules,
                },
                "callingPolicy": {"allowVoicemail": "AlwaysDisabled"},
            },
            "personal": {"me": {"searchableByProfile": false}},
        })
        .to_string();
        let v = settings_shown(
            &before,
            "mt",
            "ringtone",
            &json!({"type": "Delegate", "name": "Chime"}),
        );
        assert_eq!(
            v["mt"]["voice"]["ringtoneSettings"]["assignments"]["ringToneAssignments"],
            json!([
                {"type": "Delegate", "value": "Chime", "associatedEntityId": ""},
                {"type": "Regular", "value": "Pluck", "associatedEntityId": ""},
            ])
        );
        let change = json!({"op": "unansweredDelay", "seconds": 30});
        let v = settings_shown(&before, "mt", "forwarding", &change);
        assert_eq!(
            v["mt"]["voice"]["callRedirectionSettings"],
            cf::unanswered_delay(&rules, 30)
        );
        let add = json!({"op": "add", "member": "8:orgid:a"});
        let v = settings_shown(&before, "mt", "callGroup", &add);
        assert_eq!(
            Some(v["mt"]["voice"]["callRedirectionSettings"].clone()),
            cf::call_group_add(&rules, "8:orgid:a").or(Some(rules.clone()))
        );
        // An unknown call group edit leaves the rules as they were.
        let v = settings_shown(&before, "mt", "callGroup", &json!({"op": "x"}));
        assert_eq!(v["mt"]["voice"]["callRedirectionSettings"], rules);
        let v = settings_shown(
            &before,
            "mt",
            "delegate",
            &json!({"op": "add", "mri": "8:orgid:d"}),
        );
        assert_eq!(
            v["mt"]["delegation"]["userDelegates"]["delegates"][0]["userMri"],
            "8:orgid:d"
        );
        let v = settings_shown(&before, "personal", "nameSearchable", &json!({"on": true}));
        assert_eq!(v["personal"]["me"]["searchableByProfile"], true);
    }
}
