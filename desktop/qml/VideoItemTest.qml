pragma ComponentBehavior: Bound
import QtQuick
import com.ost.desktop

// --video-item-test=<dir> (test harness): VideoFrame drawing synthetic
// frames (src/video_item_test.rs publishes them), grabbed at each step
// into <dir>/<step>-<rhi|software>.png for the Rust side to check pixel by
// pixel: filled and cropped, fitted with and without bars, mirrored,
// rounded, straight alpha; then a new frame drawn with no timer asking for
// it; then the stream cleared.
//
// --video-item-bench=<tiles> (with --video-item-bench-secs=<n>, default
// 20; --video-item-bench-timers to also poll each tile every 33 ms as
// the QML used to): <tiles> VideoFrame tiles in a grid, fed at 30 fps.
Window {
    id: win
    readonly property var args: Qt.application.arguments
    function arg(k, d) { const a = args.find(x => x.startsWith("--" + k + "=")); return a ? a.slice(k.length + 3) : d }
    readonly property string dir: arg("video-item-test", "")
    readonly property int benchTiles: Number(arg("video-item-bench", "0"))
    readonly property bool benchTimers: args.indexOf("--video-item-bench-timers") >= 0
    readonly property string api: content.GraphicsInfo.api === GraphicsInfo.Software ? "software" : "rhi"
    // --video-item-test-rtl: the right-to-left layout (src/i18n.cpp's
    // RtlLayout) mirrors the window and then each tile back. The grab is
    // then of the window's own content item, so it shows the window's
    // mirror too; and the steps wait for the layout's first sweep, which
    // mirrors the window's content and every tile in it at once. (A
    // function, read on each tick: an item's transform list has no change
    // signal.)
    readonly property bool rtl: args.indexOf("--video-item-test-rtl") >= 0
    function laidOut() { return !rtl || content.transform.length > 0 }
    width: benchTiles > 0 ? 1280 : 330
    height: benchTiles > 0 ? 720 : 220
    visible: true
    color: "#00ff00"

    Rectangle {
        id: content
        anchors.fill: parent
        color: "#00ff00"

        // The checks' tiles.
        Item {
            visible: win.benchTiles === 0
            anchors.fill: parent
            VideoFrame { id: a; x: 0; y: 0; width: 100; height: 100; source: "vt-a" }
            VideoFrame { id: b; x: 110; y: 0; width: 100; height: 100; source: "vt-a"; fit: true }
            VideoFrame {
                id: c; x: 220; y: 0; width: 100; height: 100; source: "vt-a"
                transform: Scale { origin.x: c.width / 2; xScale: -1 }
            }
            VideoFrame { id: d; x: 0; y: 110; width: 100; height: 100; source: "vt-a"; radius: 20 }
            VideoFrame { id: e; x: 110; y: 110; width: 100; height: 100; source: "vt-a"; fit: true; letterbox: false }
            VideoFrame { id: f; x: 220; y: 110; width: 100; height: 100; source: "vt-mask" }
        }

        // The bench's tiles, as a meeting's gallery.
        Grid {
            id: grid
            visible: win.benchTiles > 0
            anchors.fill: parent
            readonly property int cols: Math.ceil(Math.sqrt(Math.max(1, win.benchTiles)))
            readonly property int rowCount: Math.ceil(Math.max(1, win.benchTiles) / cols)
            columns: cols
            spacing: 8
            Repeater {
                model: win.benchTiles
                VideoFrame {
                    id: tile
                    required property int index
                    width: (grid.width - (grid.cols - 1) * grid.spacing) / grid.cols
                    height: (grid.height - (grid.rowCount - 1) * grid.spacing) / grid.rowCount
                    source: "vb-" + index
                    radius: 6
                    visible: hasFrame
                    Timer {
                        interval: 33; repeat: true
                        running: win.benchTimers
                        onTriggered: tile.refresh()
                    }
                }
            }
        }
    }

    property int step: 0
    function grab(name, then) {
        (win.rtl ? win.contentItem : content).grabToImage(r => {
            if (!r.saveToFile(win.dir + "/" + name + "-" + win.api + ".png")) {
                console.warn("video-item-test: couldn't save", name)
                Qt.exit(3)
                return
            }
            then()
        })
    }
    // Steps wait on the items' own properties: frames come from the Rust
    // side, and are drawn without anything here asking for them.
    Timer {
        interval: 50; repeat: true
        running: win.benchTiles === 0 && win.dir.length > 0
        onTriggered: {
            if (win.step === 0 && win.laidOut() && a.hasFrame && f.hasFrame && a.frameWidth === 200) {
                win.step = 1
                win.grab("1", () => win.step = 2)
            } else if (win.step === 2 && a.frameWidth === 100) {
                win.step = 3
                win.grab("2", () => win.step = 4)
            } else if (win.step === 4 && !a.hasFrame) {
                win.step = 5
                win.grab("3", () => Qt.quit())
            }
        }
    }
    Timer {
        interval: 30000; running: win.benchTiles === 0
        onTriggered: { console.warn("video-item-test: timed out at step", win.step); Qt.exit(3) }
    }
    Timer {
        interval: Number(win.arg("video-item-bench-secs", "20")) * 1000
        running: win.benchTiles > 0
        onTriggered: Qt.quit()
    }
}
