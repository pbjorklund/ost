use super::{ListChannel, ListTeam, TeamsClient};

// Graph lists membership, not the current user's Show/Hide preferences.
// The chat service returns the properties OST writes when changing them.
fn channel_visibility(conv: &serde_json::Value) -> Option<(bool, bool)> {
    let read = |key: &str| preference(conv, key);
    read("isGeneralChannelFavorite")
        .map(|shown| (shown, true))
        .or_else(|| read("favorite").map(|shown| (shown, false)))
}

fn preference(conv: &serde_json::Value, key: &str) -> Option<bool> {
    let v = &conv["properties"][key];
    v.as_bool().or_else(|| match v.as_str()? {
        s if s.eq_ignore_ascii_case("true") => Some(true),
        s if s.eq_ignore_ascii_case("false") => Some(false),
        _ => None,
    })
}

// An account can have a membership preference but no conversation preference.
async fn member_visibility(client: &TeamsClient, channel: &str) -> Option<(bool, bool)> {
    let me = client.self_mri()?;
    let url = format!(
        "{}/v1/threads/{}/members/{}",
        client.chat_service_url(),
        crate::api::path_segment(channel),
        crate::api::path_segment(&me)
    );
    let reply: serde_json::Value = client.chat_get(&url).await.ok()?.json().await.ok()?;
    let interest = reply
        .get("interest")
        .or_else(|| reply.pointer("/member/interest"))?
        .as_str()?;
    if interest.eq_ignore_ascii_case("NotInterested") {
        Some((false, false))
    } else if interest.eq_ignore_ascii_case("Interested") {
        Some((true, false))
    } else {
        None
    }
}

type ChannelVisibility = (bool, bool);

#[derive(Default)]
pub(super) struct VisibilityCache {
    account: Option<(String, String, String)>,
    seen: std::collections::HashMap<String, ChannelVisibility>,
}

impl VisibilityCache {
    pub(super) fn set_account(&mut self, account: Option<(String, String, String)>) {
        if account.is_none() || self.account != account {
            self.seen.clear();
        }
        self.account = account;
    }

    pub(super) fn apply(
        &mut self,
        channel: &mut ListChannel,
        fresh: Option<ChannelVisibility>,
    ) -> bool {
        if self.account.is_some()
            && let Some(value) = fresh
        {
            self.seen.insert(channel.id.clone(), value);
        }
        if let Some((shown, general)) = fresh.or_else(|| self.seen.get(&channel.id).copied()) {
            channel.shown = shown;
            channel.general |= general;
            return true;
        }
        false
    }
}

pub(super) async fn apply_sidebar_preferences(
    client: &TeamsClient,
    teams: &mut [ListTeam],
) -> usize {
    // Startup and UI refreshes can overlap. Don't run two sets of reads
    // at once or replace a known preference with a failed read.
    #[cfg(not(test))]
    let mut cache = {
        static CACHE: std::sync::OnceLock<tokio::sync::Mutex<VisibilityCache>> =
            std::sync::OnceLock::new();
        CACHE.get_or_init(Default::default).lock().await
    };
    #[cfg(test)]
    let mut cache = VisibilityCache::default();
    cache.set_account(
        client
            .tenant_id()
            .zip(client.self_mri())
            .map(|(tenant, me)| (tenant, me, crate::config::profile().unwrap_or_default())),
    );
    let mut expanded = std::collections::HashMap::new();
    let mut channels: Vec<_> = teams
        .iter_mut()
        .flat_map(|team| {
            let thread = team.thread_id.as_str();
            team.channels
                .iter_mut()
                .map(move |channel| (channel.id == thread, channel))
        })
        .collect();
    let mut known = 0;
    for batch in channels.chunks_mut(16) {
        let replies =
            futures::future::join_all(batch.iter().map(|(team_thread, channel)| async move {
                let conv = crate::api::channels::chat_conversation(client, &channel.id)
                    .await
                    .ok();
                // Teams saves the fold state on the same conversation as the primary channel.
                let folded = team_thread
                    .then(|| preference(conv.as_ref()?, "collapsed"))
                    .flatten();
                let visibility = match conv.as_ref().and_then(channel_visibility) {
                    Some(visibility) => Some(visibility),
                    None => member_visibility(client, &channel.id).await,
                };
                (visibility, folded)
            }))
            .await;
        for ((_, channel), (visibility, folded)) in batch.iter_mut().zip(replies) {
            known += usize::from(cache.apply(channel, visibility));
            if let Some(folded) = folded {
                expanded.insert(channel.id.clone(), !folded);
            }
        }
    }
    for team in teams {
        if let Some(open) = expanded.get(&team.thread_id) {
            team.expanded = *open;
        }
    }
    known
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::{MockServer, Reply};
    use serde_json::json;
    use std::sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    };

    #[tokio::test]
    async fn graph_sidebar_restores_a_saved_fold_after_reload() {
        let server = MockServer::start();
        let client = server.sign_in();
        let thread = "19:test@thread.skype";
        let conversation = format!(
            "{}/v1/users/ME/conversations/{}",
            client.chat_service_url(),
            crate::api::path_segment(thread)
        );
        let saved = Arc::new(AtomicBool::new(false));
        let written = saved.clone();
        server.on("PUT", &conversation, move |request| {
            assert_eq!(request.query("name").as_deref(), Some("collapsed"));
            written.store(request.json()["collapsed"] == "true", Ordering::Relaxed);
            Reply::status(200)
        });
        server.on("GET", &conversation, move |_| Reply::json(200, json!({
            "properties": {"collapsed": saved.load(Ordering::Relaxed).to_string(), "favorite": true}
        })));
        let fresh_team = || ListTeam {
            thread_id: thread.into(),
            expanded: true,
            channels: vec![ListChannel {
                id: thread.into(),
                ..Default::default()
            }],
            ..Default::default()
        };
        for folded in [true, false] {
            crate::api::channels::set_team_collapsed(&client, thread, folded)
                .await
                .unwrap();
            let mut teams = [fresh_team()];
            assert_eq!(apply_sidebar_preferences(&client, &mut teams).await, 1);
            assert_eq!(teams[0].expanded, !folded);
        }
    }
}
