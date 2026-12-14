// Primary buttons held down (TASK-0791): `node --test desktop/tests/`.
// Teams' Fluent primary buttons are BrandBackgroundPressed while held:
// #383966 in light and dark, #1AEBFF in High contrast (measured in Teams
// web on 2026-12-13 on Post in channel and the profile card's Check your
// own settings). OST had #444791 held in light (and in dark on most), an
// older token's value; Theme.brandPressed now holds Teams' colour, and
// tst_primary_button_pressed.qml presses a primary button.
import { test } from "node:test";
import assert from "node:assert/strict";
import { readdirSync, readFileSync } from "node:fs";

const DIR = new URL("../qml/", import.meta.url);
const QML = readdirSync(DIR)
    .filter(f => f.endsWith(".qml"))
    .map(f => [f, readFileSync(new URL(f, DIR), "utf8")]);

test("Theme.brandPressed is Teams' held primary fill", () => {
    const theme = QML.find(([f]) => f === "Theme.qml")[1];
    assert.match(theme, /readonly property color brandPressed: pick\("#383966", "#383966", "#1AEBFF"\)/);
});

// The primary buttons TASK-0791 covers, each held in Theme.brandPressed.
const BUTTONS = ["CallAlert.qml", "ContentCameraDialog.qml", "ContextlessDialog.qml", "CopilotUpsellView.qml",
                 "DiscoverView.qml", "JumpButton.qml", "PlansPage.qml", "ProfileCard.qml", "SettingsParts.qml",
                 "WorkPlanSetup.qml"];

test("the primary buttons are Theme.brandPressed while held", () => {
    for (const f of BUTTONS) {
        const text = QML.find(([n]) => n === f)[1];
        assert.match(text, /\b\w+\.pressed \? [\w.]*\bbrandPressed\b/, f);
        assert.doesNotMatch(text, /\b\w+\.pressed \? [\w.]*pick\("#444791"/, f);
    }
});
