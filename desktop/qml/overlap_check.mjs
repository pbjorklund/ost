// What a view draws over itself (TASK-0785): walks a Qt Quick item tree in
// paint order (an item, then its children by z, stable) and returns what's
// wrong among the items on show:
//  - "text over text": two texts whose glyph boxes cross (over 3 px both ways;
//    with `inkOf`, by 2 x 2 px or more, but two single lines stacked one over
//    the other whose boxes touch by 3 px or less with their glyphs apart are
//    fine: a day header's date over its weekday);
//  - "text over picture": a text crossing an icon or image that isn't its own;
//  - "text covered": an opaque fill painted after a text, over it;
//  - "picture over picture": two icons or images crossing (over 3 px both
//    ways), neither holding the other;
//  - "picture covered": an opaque fill painted after an icon or image, over
//    it (the event page's … under Join, TASK-0787);
//  - "text overflows its box": a text wider (unwrapped) or taller than its
//    box, with no elide;
//  - "text runs past the side of a list": a list cuts its rows at its top and
//    bottom as they scroll, never at its sides;
//  - "text runs past the window".
// Randy's screenshot (2026-12-13) had the first and the fifth: "Select a chat
// to start messaging" over a chat's rows, and a recording row's text past the
// pane. The test harness's --chat-overlap-test runs it over the chat view at
// several sizes and themes, the Calendar's --cal-overlaps its views, card,
// page, forms and dialogs; desktop/tests/overlap_check.test.mjs over fixtures.
//
// `T` carries Qt's Text enums (the module can't import QtQuick):
// { ElideNone, NoWrap, AlignRight, AlignHCenter, AlignBottom, AlignVCenter }.

const round = v => Math.round(v * 10) / 10;

function typeOf(it) { return String(it).replace(/\(0x[0-9a-f]+.*$/, "").replace(/_QMLTYPE_\d+/, "") }

/** The nearest named (QML-defined) type above an item, to say where it is. */
function placeOf(it) {
    for (let p = it, n = 0; p && n < 12; p = p.parent, n++) {
        const t = typeOf(p);
        if (!/^QQuick/.test(t) && t !== "QObject") return t + (p.objectName ? "#" + p.objectName : "");
    }
    return "";
}

const isFlick = it => !!it && it.contentItem !== undefined && it.flicking !== undefined;
const isText = it => typeof it.text === "string" && it.text.trim() !== "" && it.font !== undefined && it.contentWidth !== undefined && it.width > 0 && it.height > 0;
// (Not Canvas: an avatar's canvas is wider than the circle it draws.)
const isPicture = it => /Image|SvgIcon|FluentIcon|IconImage/.test(typeOf(it)) && (it.children || []).length === 0;
const isFill = it => typeOf(it) === "QQuickRectangle" && !!it.color && it.color.a > 0.85 && it.width >= 4 && it.height >= 4;

function cross(a, b) {
    const w = Math.min(a.x + a.w, b.x + b.w) - Math.max(a.x, b.x), h = Math.min(a.y + a.h, b.y + b.h) - Math.max(a.y, b.y);
    return w > 3 && h > 3 ? { w: round(w), h: round(h) } : null;
}
function clipTo(r, v) {
    const x = Math.max(r.x, v.x), y = Math.max(r.y, v.y);
    return { x, y, w: Math.max(0, Math.min(r.x + r.w, v.x + v.w) - x), h: Math.max(0, Math.min(r.y + r.h, v.y + v.h) - y) };
}
function isAncestor(a, b) { for (let p = b.parent; p; p = p.parent) if (p === a) return true; return false }
function meets(a, b, min) {
    const w = Math.min(a.x + a.w, b.x + b.w) - Math.max(a.x, b.x), h = Math.min(a.y + a.h, b.y + b.h) - Math.max(a.y, b.y);
    return w >= min && h >= min ? { w: round(w), h: round(h) } : null;
}
/** Two single-line texts' boxes, one over the other, touching by 3 px or
 * less with their glyphs (ink) apart: no overlap (a 20 px date's descent
 * space over its weekday's line). */
function looseTouch(a, b, inkA, inkB) {
    if (!inkA || !inkB || meets(inkA, inkB, 1)) return false;
    const h = Math.min(a.y + a.h, b.y + b.h) - Math.max(a.y, b.y);
    return h <= 3 && (a.y + a.h <= b.y + 3 || b.y + b.h <= a.y + 3);
}

/** What of an item is on show, cut by its clipping ancestors; with the list
 * that cuts it at a side (`side`) or the other item that cuts it (`cutBy`). */
function shown(it) {
    const p = it.mapToItem(null, 0, 0);
    let r = { x: p.x, y: p.y, w: it.width, h: it.height, side: "", cutBy: "" };
    for (let a = it.parent; a; a = a.parent) {
        if (!a.clip) continue;
        const q = a.mapToItem(null, 0, 0);
        const x1 = Math.max(r.x, q.x), y1 = Math.max(r.y, q.y);
        const x2 = Math.min(r.x + r.w, q.x + a.width), y2 = Math.min(r.y + r.h, q.y + a.height);
        const list = isFlick(a) ? a : isFlick(a.parent) ? a.parent : null;
        const side = list && r.w > 0 && (x1 > r.x + 1 || x2 < r.x + r.w - 1) ? typeOf(list) : r.side;
        const cut = !list && r.w * r.h > 0 && (x2 - x1) * (y2 - y1) < r.w * r.h - 1 ? typeOf(a) : r.cutBy;
        r = { x: x1, y: y1, w: Math.max(0, x2 - x1), h: Math.max(0, y2 - y1), side, cutBy: cut };
    }
    return r;
}

/** Where a text's glyphs are (its alignment taken into account). */
function glyphs(t, T) {
    const p = t.mapToItem(null, 0, 0);
    const w = t.contentWidth, h = t.contentHeight;
    let x = p.x, y = p.y;
    if (t.horizontalAlignment === T.AlignRight) x += t.width - w; else if (t.horizontalAlignment === T.AlignHCenter) x += (t.width - w) / 2;
    if (t.verticalAlignment === T.AlignBottom) y += t.height - h; else if (t.verticalAlignment === T.AlignVCenter) y += (t.height - h) / 2;
    return { x, y, w, h };
}

/**
 * The findings under `root` (`windowWidth`: the window's content width).
 * Each is { kind, a, b?, ... } with a and b { type, text, in, x, y, w, h }.
 * `opts.inkOf(text item)`: its glyphs' rectangle in window coordinates
 * (from TextMetrics' tightBoundingRect; null for more than one line). With
 * it, texts that overlap by 2 x 2 px or more count, but for looseTouch.
 */
export function findOverlaps(root, windowWidth, T, limit = 80, opts = {}) {
    const order = [], paint = new Map();
    (function walk(it) {
        if (!it || !it.visible || it.opacity < 0.02) return;
        // Children with a negative z are painted before their parent's own
        // content (an inline code box behind a message's text).
        const ch = Array.prototype.slice.call(it.children || []).map((c, i) => ({ c, i }))
            .sort((a, b) => (a.c.z - b.c.z) || (a.i - b.i)).map(o => o.c);
        for (const c of ch) if (c.z < 0) walk(c);
        paint.set(it, order.length);
        order.push(it);
        for (const c of ch) if (!(c.z < 0)) walk(c);
    })(root);
    const texts = [], pictures = [], fills = [];
    for (const it of order) {
        if (isText(it)) {
            const v = shown(it);
            if (v.w > 2 && v.h > 2) texts.push({ it, v, g: glyphs(it, T), ink: opts.inkOf ? opts.inkOf(it) : null });
        } else if (isPicture(it)) {
            const v = shown(it);
            if (v.w > 2 && v.h > 2) pictures.push({ it, r: v });
        } else if (isFill(it)) {
            const v = shown(it);
            if (v.w > 2 && v.h > 2) fills.push({ it, r: v });
        }
    }
    const out = [];
    // (The text for the report only, never shown as HTML: its angle brackets
    // dropped rather than its tags parsed.)
    const name = (it, r) => ({ type: typeOf(it), text: String(it.text || "").replace(/[<>]/g, "").slice(0, 60), in: placeOf(it), x: round(r.x), y: round(r.y), w: round(r.w), h: round(r.h) });
    const add = (kind, a, ar, b, br, more) => { if (out.length < limit) out.push(Object.assign({ kind, a: name(a, ar) }, b ? { b: name(b, br) } : {}, more || {})) };
    for (let m = 0; m < texts.length; m++) {
        const A = texts[m], ink = clipTo(A.g, A.v);
        if (ink.w >= 1 && ink.h >= 1) {
            for (let n = m + 1; n < texts.length; n++) {
                const B = texts[n];
                if (isAncestor(A.it, B.it) || isAncestor(B.it, A.it)) continue;
                const bInk = clipTo(B.g, B.v);
                const o = opts.inkOf ? (looseTouch(ink, bInk, A.ink, B.ink) ? null : meets(ink, bInk, 2)) : cross(ink, bInk);
                if (o) add("text over text", A.it, ink, B.it, bInk, { overlap: o });
            }
            for (const P of pictures) {
                if (isAncestor(P.it, A.it) || isAncestor(A.it, P.it)) continue;
                const o = cross(ink, P.r);
                if (o) add("text over picture", A.it, ink, P.it, P.r, { overlap: o });
            }
            for (const F of fills) {
                if (paint.get(F.it) < paint.get(A.it) || isAncestor(F.it, A.it)) continue;
                const o = cross(ink, F.r);
                if (o) add("text covered", A.it, ink, F.it, F.r, { overlap: o });
            }
        }
        const t = A.it;
        const noWrap = t.wrapMode === undefined || t.wrapMode === T.NoWrap;
        if (t.elide === T.ElideNone && ((noWrap && t.contentWidth > t.width + 1.5) || t.contentHeight > t.height + 2.5))
            add("text overflows its box", t, A.g, null, null, { content: [round(t.contentWidth), round(t.contentHeight)], box: [round(t.width), round(t.height)] });
        if (A.v.side && A.v.h > 2) add("text runs past the side of a list", t, A.g, null, null, { shownW: round(A.v.w) });
        else if (A.g.x + A.g.w > windowWidth + 1 || A.g.x < -1) add("text runs past the window", t, A.g, null, null, { window: windowWidth });
    }
    for (let m = 0; m < pictures.length; m++) {
        const P = pictures[m];
        for (let n = m + 1; n < pictures.length; n++) {
            const Q = pictures[n];
            if (isAncestor(P.it, Q.it) || isAncestor(Q.it, P.it)) continue;
            const o = cross(P.r, Q.r);
            if (o) add("picture over picture", P.it, P.r, Q.it, Q.r, { overlap: o });
        }
        for (const F of fills) {
            if (paint.get(F.it) < paint.get(P.it) || isAncestor(F.it, P.it) || isAncestor(P.it, F.it)) continue;
            const o = cross(P.r, F.r);
            if (o) add("picture covered", P.it, P.r, F.it, F.r, { overlap: o });
        }
    }
    return out;
}

