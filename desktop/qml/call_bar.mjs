// The call bar's clock and its layout-shift click protection (TASK-0619),
// as Teams desktop's unified bar does them. `node --test desktop/tests/`.

/// Teams' call timer (CallDurationIndicator, formats 494225/877513):
/// MM:SS, then HH:MM:SS once there are hours, every field two digits.
export function clock(seconds) {
    const s = Math.max(0, Math.floor(seconds || 0));
    const h = Math.floor(s / 3600), m = Math.floor(s / 60) % 60, sec = s % 60;
    const two = n => (n < 10 ? "0" : "") + n;
    return (h > 0 ? two(h) + ":" + two(m) : two(m)) + ":" + two(sec);
}

/// Teams' ubarLayoutShiftProtection onClickSuppressTimeMs (live 2000).
export const SUPPRESS_MS = 2000;

/// Whether a click on the bar is swallowed: the pointer is over it and
/// the bar shifted (resized, a control came or went, one overflowed)
/// less than SUPPRESS_MS ago.
export function clickSuppressed(hovered, shiftAt, now) {
    return !!hovered && shiftAt > 0 && now - shiftAt < SUPPRESS_MS;
}
