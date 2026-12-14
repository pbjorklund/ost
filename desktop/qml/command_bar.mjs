// A command bar's overflow (Outlook's event page bar, Fluent's priority
// overflow): which of its items go under its "…" when the bar is too narrow.

/// How many of the foldable items go under "…" so the rest fit `room`:
/// `need` is the bar's width with all of them shown, `steps` the width
/// each one frees (with its gap; 0 for one not shown), in folding order
/// (the bar's last items first). 0 when everything fits; at most
/// steps.length.
export function barFold(need, room, steps) {
    let n = 0, w = need
    while (w > room && n < steps.length) {
        w -= steps[n]
        n++
    }
    return n
}
