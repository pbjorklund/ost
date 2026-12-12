import QtQuick
import QtQuick.Shapes

// Teams' mic button glyph while the mic is on
// (enableMicVolumeIndicatorInUbarMicIcon, its MicrophoneButtonVolumeRenderer):
// the regular mic, its head filled from the bottom up to your voice's level
// (normalizedMicVolumeLevel, at least 10 once there is any sound), in
// colorBrandBackgroundInvertedPressed (#C5CBFA) light, colorBrandForegroundOnLight
// (#5B5FC7) dark and colorCompoundBrandForeground1 in High contrast; the
// hovered button's in their hover tokens (#FFFFFF, #3D3E78).
Item {
    id: root
    property int size: 25
    /// The glyph's colour and the level's.
    property color color: "black"
    property color fill: "black"
    /// 0–100.
    property int level: 0
    width: size; height: size
    readonly property real shown: level <= 0 ? 0 : Math.max(level, 10)
    FluentIcon { anchors.fill: parent; name: "mic-24"; size: root.size; color: root.color }
    // The head's inside (the 24 px glyph's x 9.5–14.5, y 3.5–14.5, its
    // ends half circles of 2.5 round y 6 and 12), cut at the level.
    Shape {
        visible: root.shown > 0
        anchors.fill: parent
        preferredRendererType: Shape.CurveRenderer
        ShapePath {
            strokeWidth: -1
            fillColor: root.fill
            scale: Qt.size(root.size / 24, root.size / 24)
            PathSvg { path: root.headPath(14.5 - 11 * Math.min(100, root.shown) / 100) }
        }
    }
    /// The head's inside below `t` (in the glyph's 24 units), as SVG.
    function headPath(t) {
        const r = 2.5, f = n => n.toFixed(3)
        if (t >= 12) {
            // Only the bottom half circle: the chord, then round the bottom.
            const h = Math.sqrt(Math.max(0, r * r - (t - 12) * (t - 12)))
            return "M" + f(12 - h) + " " + f(t) + "L" + f(12 + h) + " " + f(t) + "A2.5 2.5 0 0 1 " + f(12 - h) + " " + f(t) + "Z"
        }
        const bottom = "L14.5 12A2.5 2.5 0 0 1 9.5 12"
        if (t >= 6) return "M9.5 " + f(t) + "L14.5 " + f(t) + bottom + "Z"
        // Into the top half circle: its cut part, both sides, the bottom.
        const h = Math.sqrt(Math.max(0, r * r - (6 - t) * (6 - t)))
        return "M" + f(12 - h) + " " + f(t) + "L" + f(12 + h) + " " + f(t) + "A2.5 2.5 0 0 1 14.5 6" + bottom
            + "L9.5 6A2.5 2.5 0 0 1 " + f(12 - h) + " " + f(t) + "Z"
    }
}
