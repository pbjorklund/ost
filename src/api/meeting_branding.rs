//! Your organization's meeting backgrounds (Teams Premium's custom meeting
//! backgrounds; TASK-0641), as Teams' customVideoBackgroundsService
//! `getTenantPolicyImages` reads them (Teams 26304, bundle 527114, read on
//! 2026-12-11):
//!
//! - the meeting branding policy (`teamsMeetingBrandingPolicy`) must turn
//!   them on (`enableMeetingBackgroundImages`);
//! - with ECS Host `enableLicenseCheckForTeamsPremium` on (off by default)
//!   the licence must be Teams Premium (`isTPCustomization`) or Advanced
//!   Communications (`isAdvComms`), unless ECS Calling
//!   `enableIsAdvCommsBypass`;
//! - the policy's `meetingBackgroundImages` are sorted by `order` (none
//!   counts as 0) and each is served by the media store (AMS) from its
//!   object id: `v1/objects/{id}/views/imgpsh_fullsize` for the
//!   background and `…/views/imgo` for its thumbnail.

use anyhow::{Context as _, Result};

use super::client::TeamsClient;

/// One of your organization's backgrounds.
#[derive(Debug, Clone, PartialEq)]
pub struct TenantBackground {
    /// The AMS object id.
    pub id: String,
    pub name: String,
    /// The background and its thumbnail (AMS, which wants the Skype token).
    pub src: String,
    pub thumb: String,
    /// The organization requires it (Teams' enableRequiredTenantBackground
    /// then offers only the required ones).
    pub required: bool,
}

/// The AMS object id in an image's address (Teams' amsIdRegex: the part
/// after `v1/objects/`).
pub fn ams_object_id(uri: &str) -> Option<String> {
    let at = uri.to_ascii_lowercase().find("v1/objects/")? + "v1/objects/".len();
    let id: String = uri[at..]
        .chars()
        .take_while(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_' || *c == '|')
        .collect();
    (!id.is_empty()).then_some(id)
}

/// Whether your licence lets you have them (`licence`: Teams' authz
/// licenseDetails): always unless Teams' licence check is on.
pub fn licensed(license_check: bool, adv_comms_bypass: bool, licence: &serde_json::Value) -> bool {
    let flag = |k: &str| licence.get(k).and_then(|v| v.as_bool()) == Some(true);
    !license_check || adv_comms_bypass || flag("isAdvComms") || flag("isTPCustomization")
}

/// The backgrounds the effective policies (`/beta/users/effectivePolicies`
/// with teamsMeetingBrandingPolicy) give, with `ams` the media store's
/// address; none while the policy doesn't turn them on.
pub fn from_policy(effective: &serde_json::Value, ams: &str) -> Vec<TenantBackground> {
    let Some(policy) = effective.pointer("/teamsMeetingBrandingPolicy/value") else {
        return Vec::new();
    };
    if policy
        .get("enableMeetingBackgroundImages")
        .and_then(|v| v.as_bool())
        != Some(true)
    {
        return Vec::new();
    }
    let mut images: Vec<&serde_json::Value> = policy
        .get("meetingBackgroundImages")
        .and_then(|v| v.as_array())
        .map(|a| a.iter().collect())
        .unwrap_or_default();
    // (A stable sort, as Teams' keeps equal orders as listed.)
    images.sort_by_key(|i| i.get("order").and_then(|o| o.as_i64()).unwrap_or(0));
    let ams = ams.trim_end_matches('/');
    images
        .into_iter()
        .filter_map(|i| {
            let uri = i.get("imageUri").and_then(|v| v.as_str())?;
            let object = ams_object_id(uri)?;
            Some(TenantBackground {
                name: i
                    .get("name")
                    .and_then(|v| v.as_str())
                    .unwrap_or_default()
                    .to_string(),
                src: format!("{ams}/v1/objects/{object}/views/imgpsh_fullsize"),
                thumb: format!("{ams}/v1/objects/{object}/views/imgo"),
                required: i.get("isRequired").and_then(|v| v.as_bool()) == Some(true),
                id: object,
            })
        })
        .collect()
}

/// Your organization's backgrounds, read as Teams reads them; empty when
/// the policy or the licence doesn't give any.
pub async fn tenant_backgrounds(client: &TeamsClient) -> Result<Vec<TenantBackground>> {
    // (ECS sends a flag as a boolean or as its text; the area's key may be
    // capitalized.)
    let flag = |areas: &[&str], key: &str| {
        areas
            .iter()
            .find_map(|a| super::ecs::setting(a, key))
            .is_some_and(|v| {
                v.as_bool() == Some(true)
                    || v.as_str().is_some_and(|t| t.eq_ignore_ascii_case("true"))
            })
    };
    let check = flag(&["host", "Host"], "enableLicenseCheckForTeamsPremium");
    let bypass = flag(&["calling", "Calling"], "enableIsAdvCommsBypass");
    if check && !bypass {
        // (No licence details yet: an error, so the load is tried again;
        // not a licence without Premium.)
        let licence = super::ecs::license(client)
            .await
            .context("Licence details unavailable")?;
        if !licensed(check, bypass, &licence) {
            tracing::info!(
                "meeting branding policy: not read (Teams' Premium licence check, no Premium licence)"
            );
            return Ok(Vec::new());
        }
    }
    let ams = client.ams_url().context("No media store address")?;
    let effective =
        super::custom_emoji::effective_policies(client, &["teamsMeetingBrandingPolicy"])
            .await
            .context("Meeting branding policy")?;
    let policy = effective.pointer("/teamsMeetingBrandingPolicy/value");
    tracing::info!(
        policy = policy.is_some(),
        images_on = policy
            .and_then(|p| p.get("enableMeetingBackgroundImages"))
            .and_then(|v| v.as_bool()),
        "meeting branding policy"
    );
    Ok(from_policy(&effective, &ams))
}

#[cfg(test)]
#[cfg_attr(ost_coverage, coverage(off))]
mod tests {
    use super::*;

    #[test]
    fn the_branding_policy_gives_the_backgrounds_in_their_order() {
        let p = serde_json::json!({"teamsMeetingBrandingPolicy": {"value": {
        "enableMeetingBackgroundImages": true,
        "meetingBackgroundImages": [
            {"id": "a", "name": "Lobby", "imageUri": "https://us-api.asm.skype.com/v1/objects/0-wus-d1-aaa/views/imgo", "order": 2},
            {"id": "b", "name": "Brand", "imageUri": "https://us-api.asm.skype.com/v1/objects/0-wus-d2-bbb", "isRequired": true},
            {"id": "c", "name": "Bad", "imageUri": "https://example.com/picture.png", "order": 1}
        ]}}});
        let list = from_policy(&p, "https://eu-api.asm.skype.com/");
        assert_eq!(
            list.iter().map(|b| b.name.as_str()).collect::<Vec<_>>(),
            ["Brand", "Lobby"]
        );
        assert_eq!(list[0].id, "0-wus-d2-bbb");
        assert!(list[0].required && !list[1].required);
        assert_eq!(
            list[1].src,
            "https://eu-api.asm.skype.com/v1/objects/0-wus-d1-aaa/views/imgpsh_fullsize"
        );
        assert_eq!(
            list[1].thumb,
            "https://eu-api.asm.skype.com/v1/objects/0-wus-d1-aaa/views/imgo"
        );
        // Turned off, or no policy: none.
        let off = serde_json::json!({"teamsMeetingBrandingPolicy": {"value": {"enableMeetingBackgroundImages": false, "meetingBackgroundImages": [{"imageUri": "https://x/v1/objects/0-a"}]}}});
        assert!(from_policy(&off, "https://x").is_empty());
        assert!(from_policy(&serde_json::json!({}), "https://x").is_empty());
    }

    #[test]
    fn the_licence_matters_only_with_teams_licence_check() {
        let none = serde_json::json!({});
        assert!(licensed(false, false, &none));
        assert!(!licensed(true, false, &none));
        assert!(licensed(true, true, &none));
        assert!(licensed(
            true,
            false,
            &serde_json::json!({"isTPCustomization": true})
        ));
        assert!(licensed(
            true,
            false,
            &serde_json::json!({"isAdvComms": true})
        ));
        assert_eq!(
            ams_object_id("https://h/V1/Objects/0-abc_d/views/imgo").as_deref(),
            Some("0-abc_d")
        );
        assert_eq!(ams_object_id("https://h/other"), None);
    }
}
