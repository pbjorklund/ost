// OneDrive's responsive layout in Teams (its file browser frame, measured on
// winpc by resizing Teams' OneDrive window, 2026-11-30, TASK-0402). Shared by
// OneDriveView.qml and desktop/tests/onedrive_layout.test.mjs.

/// The left pane (OneDrive, Create or upload, the views) shows only while
/// the app is at least this wide; narrower, OneDrive leaves it out and the
/// files start at the left edge.
export const NAV_MIN_WIDTH = 1024;
/// The pane's width.
export const NAV_WIDTH = 280;
/// The files area's margins: the list card is 16 in from its left and 40
/// in from the app's right edge (OneDrive's 14 px scroll bar plus 26).
export const CARD_LEFT = 16;
export const CARD_RIGHT = 40;
/// Home's Recent row: the type pills keep their names while the row has
/// this much room to spare before the filter box, their icons alone while
/// it has ICONS_ROOM, and fold into one "All ▾" menu below that.
export const LABELS_ROOM = 20;
export const ICONS_ROOM = 29;
/// Pills are 8 apart (Teams: 83 to 645 for six pills 521.74 wide).
export const PILL_SPACING = 8;

/// OneDrive fits the pills with Segoe UI's widths (14 px semibold, read
/// from Teams' frame). OST draws with OST Sans (Selawik) where Segoe UI isn't
/// installed, whose widths can differ a little, which would move the fold by a few pixels
/// (Teams' 946 wide window has 0.26 to spare): the fit takes Segoe UI's
/// widths for the names it knows and the drawn width for any other (a
/// translation).
export const SEGOE_TEXT_WIDTHS = { All: 16.71, Word: 35.02, Excel: 31.77, PowerPoint: 72.17, PDF: 25.26, More: 33.8, Folders: 46.23 };
export function fitTextWidth(name, drawnWidth) {
    return Object.prototype.hasOwnProperty.call(SEGOE_TEXT_WIDTHS, name) ? SEGOE_TEXT_WIDTHS[name] : drawnWidth;
}

export function navShown(width) {
    return width >= NAV_MIN_WIDTH;
}

/// Where the files area starts in an app `width` wide.
export function contentX(width) {
    return navShown(width) ? NAV_WIDTH : 0;
}

/// A row of pills `widths` wide, PILL_SPACING apart.
export function rowWidth(widths) {
    if (!widths.length) return 0;
    return widths.reduce((a, w) => a + w, 0) + PILL_SPACING * (widths.length - 1);
}

/// How the Recent pills show when `room` is the space from the first pill
/// to the filter box: "labels" (icon and name), "icons", or "menu" (one
/// "All ▾" pill whose menu lists every type).
export function pillMode(room, labeledWidth, iconWidth) {
    if (labeledWidth + LABELS_ROOM <= room) return "labels";
    if (iconWidth + ICONS_ROOM <= room) return "icons";
    return "menu";
}

/// A pill's width in each mode, from its text's width (OneDrive's pill
/// paddings): All 20.67 either side of its text; a type 12.67 + its 20 px
/// icon + 7 + the name + 12.67, or 45.33 alone; More 14.67 + the icon + 9
/// + "More" + 12.67, or 49.33 alone; the menu's "All ▾" 20.67 + the text
/// + 7 + a 16 px chevron + 20.67.
export function allPillWidth(textWidth) {
    return textWidth + 41.33;
}
export function typePillWidth(textWidth, labeled) {
    return labeled ? 39.67 + textWidth + 12.67 : 45.33;
}
export function morePillWidth(textWidth, labeled) {
    return labeled ? 43.67 + textWidth + 12.67 : 49.33;
}
export function menuPillWidth(textWidth) {
    return 20.67 + textWidth + 7 + 16 + 20.67;
}

// ── Columns (OneDrive's responsive behaviours and layout) ──────────────

/// OneDrive's layout (module 4524): `defs` are [min, max, priority, can
/// hide, grows past max]. Too narrow, the hideable columns drop by
/// priority (highest first); spare width is shared evenly up to each
/// maximum, then among the columns that grow past it. A dropped column
/// is 0 wide.
export function layoutWidths(t, defs) {
    const cols = defs.map(c => ({ min: c[0], max: c[1], priority: c[2], hide: c[3], unlimited: c[4], grow: 1 }));
    if (t <= 0) return cols.map(() => 0);
    const a = cols.map(c => c.min), n = cols.map(c => c.grow), shown = cols.map(() => true);
    let o = a.reduce((x, y) => x + y, 0), i = cols.length, s = cols.filter(c => c.min !== c.max).length, l = cols.filter(c => c.unlimited).length;
    const hideable = cols.map((c, idx) => ({ c: c, idx: idx })).filter(x => x.c.hide).sort((x, y) => y.c.priority - x.c.priority);
    if (o > t) {
        for (let d = 0; d < hideable.length && o > t; d++) {
            const k = hideable[d].idx;
            o -= cols[k].min; shown[k] = false; a[k] = 0; i -= n[k]; n[k] = 0; s--;
            if (cols[k].unlimited) l--;
        }
    }
    let d = t - o;
    const growable = () => cols.some((c, k) => a[k] < c.max && n[k] > 0 || a[k] >= c.max && c.unlimited);
    for (let guard = 0; d > 1 && s > 0 && growable() && i !== 0 && guard < 50; guard++) {
        const per = d / i;
        let full = 0;
        for (let k = 0; k < cols.length; k++) {
            if (!shown[k]) { a[k] = 0; continue; }
            if (a[k] >= cols[k].max) { full++; continue; }
            if (a[k] + per * n[k] > cols[k].max) { d -= cols[k].max - a[k]; a[k] = cols[k].max; s--; i -= n[k]; n[k] = 0; }
            else { a[k] += per * n[k]; d -= per * n[k]; }
        }
        if (full === cols.length) break;
    }
    const m = a.reduce((x, y) => x + y, 0);
    if (l > 0) {
        const p = (t - m) / l;
        for (let k = 0; k < cols.length; k++) if (shown[k] && cols[k].unlimited) a[k] += p * cols[k].grow;
    }
    return a;
}

/// The files table's columns for a grid `t` wide (OneDrive's
/// ODBMyFilesResponsiveBehavior): DocIcon 40, Name 210-800, Modified
/// 130-200, Modified By 130-260, File size 85-110, Sharing 75-110,
/// Activity 113-550. Too narrow, they drop in the order Sharing, File
/// size, Activity, Modified By, Modified.
/// [DocIcon, Name, Modified, Modified By, File size, Sharing, Activity].
export function responsiveWidths(t) {
    return layoutWidths(t, [[40, 40, 1, false, false], [210, 800, 1, false, true], [130, 200, 2, true, true], [130, 260, 3, true, true],
                            [85, 110, 5, true, true], [75, 110, 6, true, true], [113, 550, 4, true, true]]);
}

/// Home's and Shared's columns for a grid `t` wide (OneDrive's
/// recentResponsiveBehavior / swmResponsiveBehavior): Name 300-500 and
/// growing, Opened or Date shared 130-200, Owner or Shared by 130-260,
/// Activity 113-550; Activity drops first, then the person, then the date.
/// [Name, date, person, Activity].
export function spartanWidths(t) {
    return layoutWidths(t, [[300, 500, 1, false, true], [130, 200, 2, true, false], [130, 260, 3, true, false], [113, 550, 4, true, false]]);
}

// ── The Name cell at narrow widths (TASK-0414) ─────────────────────────
// Once a column drops, OneDrive draws the Name cell as its
// NameMetaDataCell: a line under the name that stands for the columns
// that are gone, and a small icon column at the cell's right (measured in
// Teams' OneDrive window on winpc, 2026-12-01, swept from 520 to 1300
// wide; OneDrive's recentListKey, SharedWithMeListRowRenderer and
// getListFieldsHandlerOverride, odsp-web-prod_2026-11-13.013).

/// Home's and Shared's rows: 56, or 74 once a column has dropped
/// (isExtendedHeight).
export const SPARTAN_ROW = 56;
export const SPARTAN_ROW_EXTENDED = 74;
/// The files table's rows: 49, or 63 with a line under the name.
export const FILES_ROW = 49;
export const FILES_ROW_EXTENDED = 63;

/// Whether Home's (view "recent") or Shared's (and a person's files')
/// Activity column shows an activity of OneDrive's `type`
/// (activitiesToIgnore: Home leaves out FrequentlyOpen 1, RecentlyOpen 2
/// and WeeklyOpen 3, the shared-with-you lists WeeklyOpen). The Name
/// cell's line names them all.
export function activityInColumn(view, type) {
    const t = Number(type) || 0;
    return view === "recent" ? [1, 2, 3].indexOf(t) < 0 : t !== 3;
}

/// Whether any of Home's or Shared's columns `w` ([Name, date, person,
/// Activity]) has dropped.
export function spartanExtended(w) {
    return w.slice(1).some(x => !(x > 0));
}
/// Whether only the Name column is left (OneDrive then hides the header).
export function spartanHeaderHidden(w) {
    return w.slice(1).every(x => !(x > 0));
}

/// The line Home's and Shared's Name cell adds for the columns `w`:
/// "activity" when only Activity has dropped, "person" when the person
/// has too, "dateperson" when only Name is left, else "".
export function spartanMetaLine(w) {
    const on = k => w[k] > 0;
    if (on(1) && on(2) && !on(3)) return "activity";
    if (on(1) && !on(2) && !on(3)) return "person";
    if (!on(1) && !on(2) && !on(3)) return "dateperson";
    return "";
}

/// The line's text for a row `r` ({activity: {text}, owner, modified_by,
/// modified_text}) in `view` ("recent", else a shared-with-you list), with the words `tr`
/// ({opened: "Opened %1", sharedBy: "Shared by %1", dateBy: "%1 by %2",
/// modifiedBy: "Modified by %1"}). Returns {text} or {date, person}, which
/// OneDrive draws with a "·" between them when both are there.
export function spartanMetaText(line, view, r, tr) {
    const fill = (f, ...v) => v.reduce((s, x, i) => s.replace("%" + (i + 1), x), f);
    if (line === "activity") return { text: r.activity && r.activity.text || "" };
    if (line === "person") {
        if (view === "recent") return { text: r.owner || "" };
        return { text: r.modified_by ? fill(tr.sharedBy, r.modified_by) : "" };
    }
    if (line === "dateperson") {
        if (view === "recent") return { date: r.modified_text ? fill(tr.opened, r.modified_text) : "", person: r.owner || "" };
        if (r.modified_text && r.modified_by) return { text: fill(tr.dateBy, r.modified_text, r.modified_by) };
        return { date: r.modified_text || "", person: r.modified_by ? fill(tr.modifiedBy, r.modified_by) : "" };
    }
    return { text: "" };
}

/// The Name cell's activity glyph for an activity kind (OneDrive's
/// metaDataIcons map: Edit, Comment, Reply, Share, Attach, Accounts,
/// Trending, Calendar, Groupedlist, View), as OST's icons; "" for none.
export function metaGlyph(kind) {
    return ({ edit: "edit-16", comment: "comment-16", commentResponse: "arrow-reply-16", share: "share-16", attach: "attach-20",
              mention: "mention-16", trending: "arrow-trending-20", calendar: "calendar-ltr-16", createTask: "task-list-ltr-20",
              view: "eye-16" })[kind] || "";
}

/// The line the files table's Name cell adds for its columns `w`
/// ([DocIcon, Name, Modified, Modified By, File size, Sharing,
/// Activity]): "size" when File size and Sharing have dropped,
/// "modifiedBy" when Modified By has too, "modified" when only Name is
/// left, else "".
export function filesMetaLine(w) {
    const on = k => w[k] > 0;
    if (on(4) || on(5)) return "";
    if (on(2) && on(3)) return "size";
    if (on(2)) return "modifiedBy";
    return "modified";
}
/// Whether any of the files table's columns `w` has dropped (its Name
/// cell then has the icon column).
export function filesExtended(w) {
    return w.slice(2).some(x => !(x > 0));
}

// Tiles (OneDrive's): 176 x 171 cells 8 apart, folders first and files
// from a new row 40 below (TASK-0470: built as rows, so only the rows on
// screen are made).
export const TILE_WIDTH = 176;
export const TILE_HEIGHT = 171;
export const TILE_GAP = 8;
export const TILE_GROUP_GAP = 40;
/// How many tiles fit in a row `width` wide.
export function tileColumns(width) {
    return Math.max(1, Math.floor((width + TILE_GAP) / (TILE_WIDTH + TILE_GAP)));
}
/// The rows of tiles for `items` (folders first, as listed), `cols` to a
/// row: [{items, top, height}] where `top` is the gap above the row's
/// tiles (40 before the first files row after folders) and `height` the
/// row's whole height (8 under it, but not under a group's last row).
export function tileRows(items, cols) {
    const n = Math.max(1, cols);
    const groups = [items.filter(i => i.is_folder), items.filter(i => !i.is_folder)].filter(g => g.length > 0);
    const out = [];
    groups.forEach((g, gi) => {
        for (let i = 0; i < g.length; i += n) {
            const top = gi > 0 && i === 0 ? TILE_GROUP_GAP : 0;
            const last = i + n >= g.length;
            out.push({ items: g.slice(i, i + n), top: top, height: top + TILE_HEIGHT + (last ? 0 : TILE_GAP) });
        }
    });
    return out;
}
