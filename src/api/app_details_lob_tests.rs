//! More like this for your organization's own app: its other apps are
//! "from the same developer" (left out here), an uploaded app with no
//! tenant never shows, and an app with only "Microsoft" as category has
//! nothing like it.

use super::*;
use serde_json::json;

#[test]
fn an_organizations_app_is_matched_by_category_not_by_its_siblings() {
    let me = json!({"id": "lob", "name": "Expenses", "tenantId": "t1",
                    "developerName": "Contoso", "categories": ["Productivity"]});
    let catalog = vec![
        me.clone(),
        json!({"id": "sib", "name": "Timesheets", "tenantId": "t1",
               "developerName": "Contoso", "categories": ["Productivity"]}),
        json!({"id": "up", "name": "Uploaded", "externalId": "ext-1",
               "categories": ["Productivity"]}),
        json!({"id": "other", "name": "Planner pro", "developerName": "Fabrikam",
               "categories": ["Productivity"], "largeImageUrl": "https://x.example/p.png"}),
    ];
    let got = more_like_this(&me, &catalog, &[], &HashMap::new());
    assert_eq!(
        got,
        vec![AppCard {
            id: "other".into(),
            name: "Planner pro".into(),
            short: String::new(),
            icon: "https://x.example/p.png".into(),
        }]
    );
}

#[test]
fn an_app_with_only_microsofts_category_has_nothing_like_it() {
    let me = json!({"id": "a", "categories": ["Microsoft"]});
    let catalog = vec![json!({"id": "b", "categories": ["Microsoft"]})];
    assert!(more_like_this(&me, &catalog, &[], &HashMap::new()).is_empty());
}
