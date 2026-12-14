//! Your Teams Phone lines (TASK-0631): the Calls app's tabs and the numbers
//! you can call from, made as Teams 26304's Calls app makes them (its
//! `calls-app-multiline-tabs` and `calls-app-phone-numbers` resolvers) from
//! two calling settings:
//!
//! - `teamsUserPhoneNumbers`: `{phoneNumbers: [{telephoneNumber,
//!   assignmentCategory}]}`, the category Primary, Private or Alternate.
//! - `delegationSettingsPolicy`: `{userDelegators: {delegators: [{userMri}]}}`,
//!   the people you take calls for (shared line).
//!
//! The tabs are Personal first (the primary number and the private line are
//! its own, not tabs of their own), one per other number, then one per
//! delegator. The numbers to call from are the primary one, then the
//! alternate ones; a private line takes calls only, so it isn't one.

use serde::Serialize;
use serde_json::Value;

/// Teams' id for the Personal tab (its Calls app id).
pub const PERSONAL_TAB_ID: &str = "2e5426a1-157b-4113-80e8-e81cfb4ead99";

/// A Calls app tab (Teams' CallsAppTab).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Tab {
    pub id: String,
    /// PERSONAL, PHONELINE (another of your numbers) or SLA (a delegator's
    /// shared line).
    pub tab_type: &'static str,
    /// The number, for a line's tab; empty for Personal and a delegator's
    /// (shown with the person's name and picture).
    pub display_name: String,
    pub show_avatar: bool,
    pub is_primary: bool,
    /// The number the tab's calls are on (Personal: the primary number).
    pub alternate_id: String,
    pub delegator_id: String,
    /// Personal: your private line, when you have one.
    pub private_line_id: String,
}

/// A number you can call from (Teams' CallsAppPhoneNumber).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Line {
    pub id: String,
    pub telephone_number: String,
    pub is_primary: bool,
}

fn numbers(user_numbers: &Value) -> impl Iterator<Item = (&str, &str)> {
    user_numbers["phoneNumbers"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|n| {
            let tel = n["telephoneNumber"].as_str().filter(|t| !t.is_empty())?;
            Some((tel, n["assignmentCategory"].as_str().unwrap_or_default()))
        })
}

/// A line's tab id (Teams: `multilineTabId:<number>`).
fn line_tab_id(number: &str) -> String {
    format!("multilineTabId:{number}")
}

/// The Calls app's tabs.
pub fn tabs(user_numbers: &Value, delegation: &Value) -> Vec<Tab> {
    let mut personal = Tab {
        id: PERSONAL_TAB_ID.into(),
        tab_type: "PERSONAL",
        display_name: String::new(),
        show_avatar: false,
        is_primary: true,
        alternate_id: String::new(),
        delegator_id: String::new(),
        private_line_id: String::new(),
    };
    let mut lines = Vec::new();
    for (tel, category) in numbers(user_numbers) {
        match category {
            "Primary" => personal.alternate_id = tel.to_string(),
            "Private" => personal.private_line_id = tel.to_string(),
            _ => lines.push(Tab {
                id: line_tab_id(tel),
                tab_type: "PHONELINE",
                display_name: tel.to_string(),
                show_avatar: false,
                is_primary: false,
                alternate_id: tel.to_string(),
                delegator_id: String::new(),
                private_line_id: String::new(),
            }),
        }
    }
    let delegators = delegation
        .pointer("/userDelegators/delegators")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|d| d["userMri"].as_str().filter(|m| !m.is_empty()))
        .map(|mri| Tab {
            id: mri.to_string(),
            tab_type: "SLA",
            display_name: String::new(),
            show_avatar: true,
            is_primary: false,
            alternate_id: String::new(),
            delegator_id: mri.to_string(),
            private_line_id: String::new(),
        });
    std::iter::once(personal)
        .chain(lines)
        .chain(delegators)
        .collect()
}

/// The numbers you can call from: the primary one first, then the
/// alternate ones (Teams' list skips a private line and numbers of an
/// unknown category).
pub fn lines(user_numbers: &Value) -> Vec<Line> {
    let mut out = Vec::new();
    for (tel, category) in numbers(user_numbers) {
        match category {
            "Primary" => out.insert(
                0,
                Line {
                    id: PERSONAL_TAB_ID.into(),
                    telephone_number: tel.to_string(),
                    is_primary: true,
                },
            ),
            "Alternate" => out.push(Line {
                id: line_tab_id(tel),
                telephone_number: tel.to_string(),
                is_primary: false,
            }),
            _ => {}
        }
    }
    out
}

/// Whether there is a choice to show: more than one number to call from,
/// with multi-line calling on (ECS calling.enableMultilineCalling).
pub fn has_line_choice(user_numbers: &Value, multiline: bool) -> bool {
    multiline && lines(user_numbers).len() > 1
}

#[cfg(test)]
#[cfg_attr(ost_coverage, coverage(off))]
mod tests {
    use super::*;
    use serde_json::json;

    fn numbers() -> Value {
        json!({"phoneNumbers": [
            {"telephoneNumber": "+14255550101", "assignmentCategory": "Alternate"},
            {"telephoneNumber": "+14255550100", "assignmentCategory": "Primary"},
            {"telephoneNumber": "+14255550199", "assignmentCategory": "Private"},
            {"telephoneNumber": "", "assignmentCategory": "Alternate"},
            {"assignmentCategory": "Primary"}
        ]})
    }

    #[test]
    fn tabs_as_teams_makes_them() {
        let delegation = json!({"userDelegators": {"delegators": [
            {"userMri": "8:orgid:boss-1"}, {"userMri": ""}
        ]}});
        let t = tabs(&numbers(), &delegation);
        let kinds: Vec<_> = t.iter().map(|t| t.tab_type).collect();
        assert_eq!(kinds, ["PERSONAL", "PHONELINE", "SLA"]);
        // Personal carries the primary number and the private line.
        assert_eq!(t[0].id, PERSONAL_TAB_ID);
        assert_eq!(
            (t[0].alternate_id.as_str(), t[0].private_line_id.as_str()),
            ("+14255550100", "+14255550199")
        );
        assert!(t[0].is_primary && !t[0].show_avatar);
        // The other number's tab is named with it.
        assert_eq!(t[1].id, "multilineTabId:+14255550101");
        assert_eq!(t[1].display_name, "+14255550101");
        assert_eq!(t[1].alternate_id, "+14255550101");
        // A delegator's shows the person.
        assert_eq!(
            (t[2].id.as_str(), t[2].delegator_id.as_str()),
            ("8:orgid:boss-1", "8:orgid:boss-1")
        );
        assert!(t[2].show_avatar);
    }

    #[test]
    fn without_numbers_or_delegators_only_personal() {
        let t = tabs(&json!({}), &json!(null));
        assert_eq!(t.len(), 1);
        assert_eq!(t[0].tab_type, "PERSONAL");
        assert_eq!(t[0].alternate_id, "");
    }

    #[test]
    fn lines_to_call_from() {
        let l = lines(&numbers());
        let tels: Vec<_> = l.iter().map(|l| l.telephone_number.as_str()).collect();
        // Primary first; the private line takes calls only.
        assert_eq!(tels, ["+14255550100", "+14255550101"]);
        assert!(l[0].is_primary && !l[1].is_primary);
        assert!(has_line_choice(&numbers(), true));
        assert!(!has_line_choice(&numbers(), false));
        assert!(!has_line_choice(
            &json!({"phoneNumbers": [{"telephoneNumber": "+1", "assignmentCategory": "Primary"}]}),
            true
        ));
    }
}
