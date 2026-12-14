// What a view draws over itself (desktop/qml/overlap_check.mjs, TASK-0785),
// over item trees modelled on the chat view. `node --test desktop/tests/`.
import { test } from "node:test";
import assert from "node:assert/strict";
import { findOverlaps } from "../qml/overlap_check.mjs";

const T = { ElideNone: 3, NoWrap: 0, AlignRight: 2, AlignHCenter: 4, AlignBottom: 0x40, AlignVCenter: 0x80 };

// A minimal Qt Quick item: its own x, y, size and children, mapped to the
// window through its parents.
function item(type, props, children = []) {
    const it = Object.assign({ visible: true, opacity: 1, z: 0, x: 0, y: 0, width: 0, height: 0, clip: false, parent: null, children }, props);
    it.toString = () => type + "(0x1)";
    it.mapToItem = (_to, px, py) => {
        let x = it.x + px, y = it.y + py;
        for (let p = it.parent; p; p = p.parent) { x += p.x; y += p.y }
        return { x, y };
    };
    for (const c of children) c.parent = it;
    return it;
}
const text = (s, props) => item("QQuickText", Object.assign({ text: s, font: {}, elide: T.ElideNone, wrapMode: T.NoWrap, contentWidth: props.width, contentHeight: props.height }, props));
// A ListView: its rows under its content item, cut at its edges.
function list(props, rows) {
    const content = item("QQuickItem", { width: props.width, height: props.height }, rows);
    const l = item("QQuickListView", Object.assign({ clip: true, flicking: false }, props), [content]);
    l.contentItem = content;
    return l;
}

test("the empty view's text over a chat's rows is text over text (Randy's screenshot)", () => {
    const row = text("OST Test 1 started recording.", { x: 230, y: 330, width: 190, height: 16 });
    const rows = list({ x: 0, y: 60, width: 1000, height: 600 }, [row]);
    const empty = text("Select a chat to start messaging", { x: 400, y: 380, width: 230, height: 19 });
    const root = item("Conversation_QMLTYPE_12", { width: 1000, height: 700 }, [rows, empty]);
    const f = findOverlaps(root, 1000, T);
    assert.deepEqual(f.map(x => x.kind), ["text over text"]);
    assert.equal(f[0].b.text, "Select a chat to start messaging");
    // Fixed: the empty view isn't on show while a chat is open.
    empty.visible = false;
    assert.deepEqual(findOverlaps(root, 1000, T), []);
});

test("an event row's text past the list's side is caught (Randy's screenshot)", () => {
    // The text is as wide as the row less its margins, but starts after the
    // time in front of it, so it runs past the list's right edge.
    const stamp = text("Yesterday 1:24 AM", { x: 0, y: 0, width: 120, height: 16 });
    const label = text("Recording has been saved to OST Test 1's OneDrive and will expire in 119 days. Remove expiration",
        { x: 132, y: 0, width: 836, height: 16, wrapMode: 1 });
    const row = item("QQuickRow", { x: 72, y: 200, width: 968, height: 16 }, [stamp, label]);
    const rows = list({ x: 0, y: 0, width: 1000, height: 600 }, [row]);
    const root = item("Conversation_QMLTYPE_12", { width: 1000, height: 700 }, [rows]);
    const f = findOverlaps(root, 1000, T);
    assert.deepEqual(f.map(x => x.kind), ["text runs past the side of a list"]);
    // Fixed: the text wraps in what's left beside the time.
    label.width = 1000 - 72 - 132 - 72;
    label.contentWidth = label.width; label.height = 32; label.contentHeight = 32;
    assert.deepEqual(findOverlaps(root, 1000, T), []);
});

test("rows cut at a list's top and bottom as it scrolls are fine", () => {
    const top = text("half shown at the top", { x: 40, y: -8, width: 200, height: 16 });
    const rows = list({ x: 0, y: 60, width: 1000, height: 600 }, [top]);
    assert.deepEqual(findOverlaps(item("Conversation_QMLTYPE_12", { width: 1000, height: 700 }, [rows]), 1000, T), []);
});

test("an opaque fill painted after a text covers it; one painted before is its background", () => {
    const t = text("the newest message", { x: 40, y: 560, width: 200, height: 20 });
    const bubble = item("QQuickRectangle", { x: 30, y: 550, width: 240, height: 40, color: { a: 1 } });
    const box = item("QQuickRectangle", { x: 0, y: 570, width: 1000, height: 100, color: { a: 1 } });
    const root = item("Conversation_QMLTYPE_12", { width: 1000, height: 700 }, [bubble, t, box]);
    const f = findOverlaps(root, 1000, T);
    assert.deepEqual(f.map(x => x.kind), ["text covered"]);
    box.y = 600;
    assert.deepEqual(findOverlaps(root, 1000, T), []);
});

test("a text wider than its box without elide overflows it; with elide it doesn't", () => {
    const t = text("a long chat name that doesn't fit", { x: 10, y: 10, width: 100, height: 20, contentWidth: 230 });
    const root = item("ChatList_QMLTYPE_3", { width: 400, height: 100 }, [t]);
    assert.deepEqual(findOverlaps(root, 400, T).map(x => x.kind), ["text overflows its box"]);
    t.elide = 1;
    t.contentWidth = 100;
    assert.deepEqual(findOverlaps(root, 400, T), []);
});

test("a box painted behind a text (negative z, an inline code box) doesn't cover it", () => {
    const box = item("QQuickRectangle", { x: 2, y: 2, width: 60, height: 16, z: -1, color: { a: 1 } });
    const t = text("let x = 1", { x: 40, y: 100, width: 200, height: 20 }, );
    t.children = [box]; box.parent = t;
    const root = item("Conversation_QMLTYPE_12", { width: 1000, height: 700 }, [t]);
    assert.deepEqual(findOverlaps(root, 1000, T), []);
    // The same box in front of the text covers it.
    box.z = 1;
    assert.deepEqual(findOverlaps(root, 1000, T).map(x => x.kind), ["text covered"]);
});

test("a report's text keeps no angle brackets", () => {
    const a = text("<b>bold</b> over", { x: 10, y: 10, width: 100, height: 20 });
    const b = text("another", { x: 20, y: 12, width: 100, height: 20 });
    const f = findOverlaps(item("Conversation_QMLTYPE_12", { width: 400, height: 100 }, [a, b]), 400, T);
    assert.equal(f[0].a.text, "bbold/b over");
});

// The Calendar (TASK-0787): with glyph boxes from TextMetrics (inkOf), as
// the Calendar's --cal-overlaps passes them.
const inks = new Map();
const withInk = (t, ink) => { inks.set(t, ink); return t };
const inkOf = t => inks.get(t) || null;
const icon = (props) => item("FluentIcon_QMLTYPE_7", Object.assign({ width: 20, height: 20 }, props));

test("a day header's date over its weekday: boxes touching by 2 px, glyphs apart, is fine", () => {
    // 1184x650 on main: the date's 27 px box ends 2 px into the weekday's.
    const date = withInk(text("14", { x: 296, y: 69, width: 22, height: 27 }), { x: 297, y: 74, w: 20, h: 15 });
    const day = withInk(text("Mon", { x: 296, y: 94, width: 25, height: 16 }), { x: 296, y: 97, w: 24, h: 9 });
    const root = item("CalendarView_QMLTYPE_9", { width: 1184, height: 650 }, [date, day]);
    assert.deepEqual(findOverlaps(root, 1184, T, 80, { inkOf }), []);
});

test("glyphs that overlap by 3 px are text over text, whatever the boxes", () => {
    const date = withInk(text("14", { x: 296, y: 69, width: 22, height: 27 }), { x: 297, y: 74, w: 20, h: 15 });
    const low = withInk(text("Mon", { x: 296, y: 94, width: 25, height: 16 }), { x: 296, y: 86, w: 24, h: 9 }); // 86..95 into 74..89
    const root = item("CalendarView_QMLTYPE_9", { width: 1184, height: 650 }, [date, low]);
    assert.deepEqual(findOverlaps(root, 1184, T, 80, { inkOf }).map(x => x.kind), ["text over text"]);
});

test("boxes over 3 px into each other, or side by side, are text over text with inkOf", () => {
    const date = withInk(text("14", { x: 296, y: 69, width: 22, height: 27 }), { x: 297, y: 74, w: 20, h: 15 });
    const deep = withInk(text("Mon", { x: 296, y: 92, width: 25, height: 16 }), { x: 296, y: 95, w: 24, h: 9 }); // boxes 4 px
    assert.equal(findOverlaps(item("CalendarView_QMLTYPE_9", { width: 1184, height: 650 }, [date, deep]), 1184, T, 80, { inkOf }).length, 1);
    const left = withInk(text("Busy", { x: 0, y: 0, width: 30, height: 16 }), { x: 0, y: 3, w: 27, h: 10 });
    const right = withInk(text("Tentative", { x: 28, y: 0, width: 60, height: 16 }), { x: 31, y: 3, w: 56, h: 10 });
    assert.equal(findOverlaps(item("CalendarView_QMLTYPE_9", { width: 400, height: 100 }, [left, right]), 400, T, 80, { inkOf }).length, 1);
});

test("the event page's … under Join is a picture covered; folded under …, nothing (TASK-0787)", () => {
    // 1008x712 on main: … at x 697-717, Join's outlined button from 701, painted after it.
    const more = icon({ x: 697, y: 66 });
    const join = item("QQuickRectangle", { x: 701, y: 61, width: 81, height: 31, color: { a: 1 } }, [icon({ x: 13, y: 5 })]);
    const bar = item("QQuickRow", { x: 0, y: 0, width: 1008, height: 100 }, [more, join]);
    const root = item("MeetingForm_QMLTYPE_4", { width: 1008, height: 712 }, [bar]);
    // (The two icons cross by 3 px only; Join's fill painted over the … is what hides it.)
    assert.deepEqual(findOverlaps(root, 1008, T, 80, { inkOf }).map(x => x.kind), ["picture covered"]);
    more.visible = false; // folded under the bar's …
    assert.deepEqual(findOverlaps(root, 1008, T, 80, { inkOf }), []);
});

test("two icons over each other are picture over picture", () => {
    const a = icon({ x: 100, y: 10 }), b = icon({ x: 108, y: 12 });
    assert.deepEqual(findOverlaps(item("MeetingForm_QMLTYPE_4", { width: 400, height: 100 }, [a, b]), 400, T).map(x => x.kind), ["picture over picture"]);
});

test("an icon over a text is text over picture; moved clear of it, nothing", () => {
    const t = text("Join", { x: 740, y: 66, width: 26, height: 19 });
    const i = icon({ x: 735, y: 66 });
    assert.deepEqual(findOverlaps(item("MeetingForm_QMLTYPE_4", { width: 1008, height: 712 }, [t, i]), 1008, T).map(x => x.kind), ["text over picture"]);
    i.x = 700;
    assert.deepEqual(findOverlaps(item("MeetingForm_QMLTYPE_4", { width: 1008, height: 712 }, [t, i]), 1008, T), []);
});
