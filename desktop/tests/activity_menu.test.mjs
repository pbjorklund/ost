// An Activity item's ··· menu (TASK-0635).
import { test } from "node:test";
import assert from "node:assert/strict";
import { menuFor, turnOffKeys } from "../qml/activity_menu.mjs";

test("Teams' rows per kind of activity", () => {
    assert.deepEqual(menuFor({ kind: "mention", activity_type: "mention", activity_subtype: "person" }), ["read", "remove"]);
    assert.deepEqual(menuFor({ kind: "reaction", activity_type: "reactionInChat", activity_subtype: "like" }), ["read", "remove", "-", "settings", "offReactions"]);
    assert.deepEqual(menuFor({ kind: "reaction", activity_type: "reaction" }), ["read", "remove", "-", "settings", "offReactions"]);
    assert.deepEqual(menuFor({ kind: "mention", activity_type: "mention", activity_subtype: "Channel" }), ["read", "remove", "-", "settings", "offMentions"]);
    assert.deepEqual(menuFor({ kind: "mention", activity_type: "mention", activity_subtype: "team" }), ["read", "remove", "-", "settings", "offMentions"]);
    assert.deepEqual(menuFor({ kind: "app", activity_type: "msGraph", app_name: "Calendar" }), ["read", "remove", "-", "settings", "offApp"]);
    assert.deepEqual(menuFor({ kind: "app", activity_type: "msGraph", app_name: "" }), ["read", "remove"]);
    assert.deepEqual(menuFor({ kind: "missedCall", activity_type: "call", activity_subtype: "missedCall" }), ["callBack", "chat", "remove"]);
    assert.deepEqual(menuFor({ kind: "reply", activity_type: "reply" }), ["read", "remove"]);
});

test("turning a kind off names Teams' settings", () => {
    assert.deepEqual(turnOffKeys("offReactions"), ["Like", "LikeInChat_v2"]);
    assert.deepEqual(turnOffKeys("offMentions"), ["Mention_Team", "Visible_ChannelMention_v2"]);
    assert.deepEqual(turnOffKeys("offApp"), []);
});
