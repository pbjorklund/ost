// A group chat's audio drop-in as Teams builds it (TASK-0652; Teams 26304,
// the live roster chunk 805363: the header roster 349182 `hI`, the popover
// 242900 `J` and the "Ring others to join" dialog `W`). Read from the
// bundle on 2026-12-11.

/// Whether an id is a person's (Teams' isUserMri, 573139 `X`: the `8:` user
/// prefixes), not a bot or app; the live roster lists only people.
export function isPerson(id) {
    return /^8:/.test(String(id || ""));
}

/// The avatars the header's live roster button shows (349182 `l`): all of
/// them up to 3, else 1 and the rest as a "+N" count.
export function visibleAvatars(count) {
    return count <= 3 ? count : 1;
}

const same = (a, b) => String(a || "").toLowerCase() === String(b || "").toLowerCase();

/// Who "Ring others to join" lists (`W`): the chat's members except you
/// and anyone in the call, in the chat's order.
export function ringable(members, inCall, me) {
    return (members || []).filter(m => m && m.id && !same(m.id, me) && !(inCall || []).some(p => same(p.id, m.id)));
}

/// Whether the popover offers "Ring others to join" (`J`'s `L`): only
/// while you are in the call.
export function canRing(inCall, me) {
    return !!me && (inCall || []).some(p => same(p.id, me));
}

/// Whom Ring rings: the ticked members still listed (`W`'s `j`); Ring all
/// rings every listed member (`Y`).
export function toRing(listed, ticked, all) {
    if (all) return (listed || []).slice();
    const t = ticked || [];
    return (listed || []).filter(m => t.some(id => same(id, m.id)));
}
