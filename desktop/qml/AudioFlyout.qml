pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Window
import QtQuick.Controls

// Teams' in-call audio options (audio-button-configure-popover, measured on
// winpc), opened from the Mic chevron: "Speaker" with the output devices as
// radios and the volume slider, a divider, then "Microphone" with the input
// devices and the level meter. 315.3 wide, padding 16, scrolling within the
// window. Picking a device moves the call to it at once. Then, as Teams
// shows them with working audio devices (measured in Teams in a call,
// 2026-11-08): a divider, "Noise suppression" with its switch (a 36 px row,
// the 40 x 20 switch at the right edge), a divider and "More audio
// settings". Where voice isolation is supported (OST has its own,
// TASK-0181), Teams' Background noise only / Voice isolation radios follow
// the switch (NoiseSuppressionChoice).
Popup {
    id: root
    /// The window's theme, typed (one context lookup for the whole file).
    readonly property Theme th: theme
    property bool muted: false
    signal toggleMute()
    signal moreAudioSettings()
    width: 315.3
    height: Math.min(col.implicitHeight + 33.3, maxHeight)
    property real maxHeight: 576
    padding: 0
    background: FluentSurface { depth: 16; radius: 4; color: root.th.surface }

    property var devices: ({ inputs: [], outputs: [] })
    property string mic: ""
    property string speaker: ""
    property int volume: 50
    /// The speaker volume was set (kept as the speakerVolume setting by
    /// the call window).
    signal volumeKept(int volume)
    /// The speaker's mute was pressed: the call window mutes it, or puts
    /// back the volume it had (one volume to come back to for every
    /// control), and sets volume to what the speaker has now. Elsewhere
    /// (the pre-join) the flyout mutes it itself.
    signal speakerMuteToggled()
    property bool callMutesSpeaker: false
    property int volumeBeforeMute: 50
    property int level: 0
    property bool noiseSuppression: true
    /// Joined with Room audio (voice isolation is then unavailable).
    property bool roomAudio: false
    property bool musicMode: false
    property bool musicInFlyout: false
    /// A 1:1 call (Teams' P2P call type): Spatial audio shows off and
    /// disabled there.
    property bool oneToOne: false
    property bool spatialCapable: false
    /// Teams' flyout modes: "" (in a call: everything), "speaker" or "mic"
    /// (the pre-join's device rows: speakerOnly / microphoneOnly, just that
    /// section, a divider and More audio settings).
    property string mode: ""
    readonly property bool showSpeaker: mode !== "mic"
    readonly property bool showMic: mode !== "speaker"
    readonly property bool showEffects: mode === ""
    property bool spatialOn: false
    onOpened: {
        spatialCapable = callBackend.spatialAudioCapable()
        spatialOn = settingsBackend.setting("spatialAudio") === "true"
        musicMode = settingsBackend.setting("musicMode") === "on"
        musicInFlyout = settingsBackend.setting("musicModeInFlyout") === "on"
        noiseSuppression = settingsBackend.setting("noiseSuppression") !== "off"
        devices = JSON.parse(callBackend.audioDevices())
        // A saved device that isn't connected: the default is in use.
        mic = (devices.inputs || []).indexOf(settingsBackend.setting("micDevice")) >= 0 ? settingsBackend.setting("micDevice") : ""
        speaker = (devices.outputs || []).indexOf(settingsBackend.setting("speakerDevice")) >= 0 ? settingsBackend.setting("speakerDevice") : ""
        volume = callBackend.speakerVolume()
        flick.contentY = 0
    }
    function spatialRowForTest() {
        const p = spatialItem.mapToItem(col, 0, 0)
        const d = micDivider.mapToItem(col, 0, 0)
        return { usable: spatialItem.usable, on: spatialItem.shownOn, capable: root.spatialCapable, oneToOne: root.oneToOne, setting: settingsBackend.setting("spatialAudio"), y: p.y, h: spatialItem.height,
                 dividerGap: p.y - d.y - micDivider.height }
    }
    function toggleSpatialForTest() {
        if (!spatialItem.usable) return
        root.spatialOn = !root.spatialOn
        settingsBackend.setSetting("spatialAudio", root.spatialOn ? "true" : "false")
    }
    // The meter follows the microphone while the flyout is open.
    Timer { running: root.opened; interval: 100; repeat: true; onTriggered: root.level = root.muted ? 0 : callBackend.micLevel() }

    Flickable {
        id: flick
        anchors.fill: parent
        contentHeight: col.implicitHeight + 33.3
        clip: true
        boundsBehavior: Flickable.StopAtBounds
        ScrollBar.vertical: ScrollBar { policy: ScrollBar.AsNeeded }
        Column {
            id: col
            x: 16.7; y: 16.7; width: 268

            Label12 { visible: root.showSpeaker; text: qsTr("Speaker", "calling:kp3u3qpn") }
            Repeater {
                // Each speaker; with none chosen, the system's default is.
                model: root.showSpeaker ? root.devices.outputs || [] : []
                DeviceRow {
                    required property var modelData
                    name: modelData
                    chosen: (root.speaker || root.devices.defaultOutput || "") === modelData
                    onPicked: { root.speaker = modelData; settingsBackend.setSetting("speakerDevice", modelData) }
                }
            }
            // Volume: the speaker button, then a 233 px track with a 16 px thumb.
            Item {
                visible: root.showSpeaker
                width: 268; height: 31.3
                Rectangle {
                    id: hcFill1
                    x: -6; width: 32; height: 31.3; radius: 4
                    color: spkHover.hovered ? root.th.menuHover : "transparent"
                    FluentIcon { x: 6; anchors.verticalCenter: parent.verticalCenter; name: "flyout-speaker-20"; size: 20; color: root.th.onFill(hcFill1, root.th.textStrong) }
                    HoverHandler { id: spkHover; cursorShape: Qt.PointingHandCursor }
                    // Muting keeps the volume to come back to (Teams mutes
                    // the call's speaker; its slider stays where it was).
                    TapHandler {
                        onTapped: {
                            // (The call window sets volume to what it put.)
                            if (root.callMutesSpeaker) { root.speakerMuteToggled(); return }
                            if (root.volume > 0) { root.volumeBeforeMute = root.volume; root.volume = 0 }
                            else root.volume = root.volumeBeforeMute > 0 ? root.volumeBeforeMute : 50
                            callBackend.setSpeakerVolume(root.volume)
                        }
                    }
                    Accessible.role: Accessible.Button
                    Accessible.name: root.volume > 0 ? qsTr("Mute speaker") : qsTr("Unmute speaker")
                }
                Item {
                    id: slider
                    x: 19; width: 249; height: 24; y: 3.6
                    readonly property real trackX: 8
                    readonly property real trackW: 233
                    Rectangle { x: slider.trackX; y: 11; width: slider.trackW; height: 2; radius: 8; color: root.th.textSecondary }
                    Rectangle { x: slider.trackX; y: 11; width: slider.trackW * root.volume / 100; height: 2; radius: 8; color: root.th.brand }
                    Rectangle {
                        x: slider.trackX + slider.trackW * root.volume / 100 - 8; y: 4
                        width: 16; height: 16; radius: 8
                        color: root.th.brand
                    }
                    MouseArea {
                        anchors.fill: parent
                        cursorShape: Qt.PointingHandCursor
                        function setFrom(mx) {
                            root.volume = Math.round(Math.max(0, Math.min(1, (mx - slider.trackX) / slider.trackW)) * 100)
                            callBackend.setSpeakerVolume(root.volume)
                        }
                        onPressed: m => setFrom(m.x)
                        onPositionChanged: m => { if (pressed) setFrom(m.x) }
                        // Kept once the drag ends (Teams remembers the volume).
                        onReleased: root.volumeKept(root.volume)
                    }
                    Accessible.role: Accessible.Slider
                    Accessible.name: qsTr("Speaker Volume control")
                }
            }
            Item { visible: root.showSpeaker; width: 268; height: 10 }
            Rectangle { visible: root.showSpeaker; width: 268; height: 1 / Screen.devicePixelRatio; color: root.th.divider }
            Item { visible: root.mode === ""; width: 268; height: 14.7 }

            Label12 { visible: root.showMic; text: qsTr("Microphone") }
            Repeater {
                model: root.showMic ? root.devices.inputs || [] : []
                DeviceRow {
                    required property var modelData
                    name: modelData
                    chosen: (root.mic || root.devices.defaultInput || "") === modelData
                    onPicked: { root.mic = modelData; settingsBackend.setSetting("micDevice", modelData) }
                }
            }
            // The mic button (mute) and Teams' 17-bar level meter.
            Item {
                visible: root.showMic
                width: 268; height: 31.3
                Rectangle {
                    id: hcFill2
                    width: 32; height: 31.3; radius: 4
                    color: micHover.hovered ? root.th.menuHover : "transparent"
                    FluentIcon { x: 8; anchors.verticalCenter: parent.verticalCenter; name: root.muted ? "flyout-mic-off-16" : "flyout-mic-16"; size: 16; color: root.th.onFill(hcFill2, root.th.textStrong) }
                    HoverHandler { id: micHover; cursorShape: Qt.PointingHandCursor }
                    TapHandler { onTapped: root.toggleMute() }
                    Accessible.role: Accessible.Button
                    Accessible.name: root.muted ? qsTr("Unmute") : qsTr("Mute")
                }
                Repeater {
                    model: 17
                    Rectangle {
                        required property int index
                        x: 35 + index * 14.2; anchors.verticalCenter: parent.verticalCenter
                        width: 6; height: 16; radius: 3
                        // Lit up to the level, as Teams' scalable meter does.
                        color: (index + 1) / 17 <= root.level / 100 ? root.th.brand : root.th.stroke
                    }
                }
            }
            Item { visible: root.showMic; width: 268; height: 10.7 }
            Rectangle { id: micDivider; visible: root.showMic; width: 268; height: 1 / Screen.devicePixelRatio; color: root.th.divider }
            // 10 from the microphone divider to the effects section
            // (measured on winpc 2026-11-19): Teams' flyout is a column
            // with a 10 px row gap (audioFlyoutFlex); the microphone
            // section adds its own 4 px padding-top (microphoneSelection:
            // the 14.7 under the speaker divider), the effects section none
            // (audio-flyout-effects-section, 693727; its visual-refresh
            // class is ECS enableUbarVisualRefresh only).
            Item { visible: root.showEffects; width: 268; height: 10 }
            // Teams' Spatial audio row, first in the flyout's effects
            // section (SpatialAudioContainer at FLYOUT: no description, no
            // info button; measured on winpc 2026-11-19): a 36 px row,
            // "Spatial audio" 14/20 #242424 8.67 down, the 40 x 20 switch
            // 228 in and 8 down, Noise suppression's row right under it.
            // Teams shows it wherever spatial audio is available (desktop);
            // off and disabled when the speaker can't play it (not stereo,
            // or Bluetooth) or in a 1:1 call. Its switch is the device
            // setting Settings ▸ Devices keeps; mid-meeting the call
            // switches at once (calling::spatial, x-much2 renegotiated).
            Item {
                id: spatialItem
                visible: root.showEffects
                readonly property bool usable: root.spatialCapable && !root.oneToOne
                readonly property bool shownOn: usable && root.spatialOn
                width: 268; height: 36
                Text {
                    y: 8.67; height: 18.67
                    verticalAlignment: Text.AlignVCenter
                    text: qsTr("Spatial audio")
                    font.family: root.th.font; font.pixelSize: 14
                    color: root.th.text
                }
                Rectangle {
                    x: 228; y: 8
                    width: 40; height: 20; radius: 10
                    color: spatialItem.shownOn ? (spHover.hovered ? root.th.brandHover : root.th.brandFill) : "transparent"
                    border.color: spatialItem.shownOn ? "transparent" : spatialItem.usable ? root.th.textStrong : root.th.divider
                    Rectangle {
                        width: 14; height: 14; radius: 7
                        anchors.verticalCenter: parent.verticalCenter
                        x: spatialItem.shownOn ? parent.width - width - 3 : 3
                        color: spatialItem.shownOn ? root.th.hc("white", "#000000") : spatialItem.usable ? root.th.textStrong : root.th.disabled
                    }
                }
                HoverHandler { id: spHover; enabled: spatialItem.usable; cursorShape: Qt.PointingHandCursor }
                TapHandler {
                    enabled: spatialItem.usable
                    onTapped: {
                        root.spatialOn = !root.spatialOn
                        settingsBackend.setSetting("spatialAudio", root.spatialOn ? "true" : "false")
                    }
                }
                Accessible.role: Accessible.CheckBox
                Accessible.name: qsTr("Spatial audio")
                Accessible.checked: spatialItem.shownOn
            }
            // Noise suppression (Fluent Switch with its label before it).
            Item {
                visible: root.showEffects
                width: 268; height: 36
                Text {
                    anchors.verticalCenter: parent.verticalCenter
                    text: qsTr("Noise suppression")
                    font.family: root.th.font; font.pixelSize: 14
                    color: root.th.text
                }
                Rectangle {
                    id: nsSwitch
                    x: 268 - 40.3; anchors.verticalCenter: parent.verticalCenter
                    width: 40; height: 20; radius: 10
                    color: root.noiseSuppression ? (nsHover.hovered ? root.th.brandHover : root.th.brandFill) : "transparent"
                    border.color: root.noiseSuppression ? "transparent" : root.th.textStrong
                    Rectangle {
                        width: 14; height: 14; radius: 7
                        anchors.verticalCenter: parent.verticalCenter
                        x: root.noiseSuppression ? parent.width - width - 3 : 3
                        color: root.noiseSuppression ? root.th.hc("white", "#000000") : root.th.textStrong
                    }
                }
                HoverHandler { id: nsHover; cursorShape: Qt.PointingHandCursor }
                TapHandler {
                    onTapped: {
                        root.noiseSuppression = !root.noiseSuppression
                        callBackend.setNoiseSuppression(root.noiseSuppression)
                    }
                }
                Accessible.role: Accessible.CheckBox
                Accessible.name: qsTr("Noise suppression")
                Accessible.checked: root.noiseSuppression
            }
            // Teams' choice under the switch (no info buttons in the flyout).
            NoiseSuppressionChoice {
                visible: root.showEffects
                width: 268
                noiseOn: root.noiseSuppression
                roomAudio: root.roomAudio
            }
            // High fidelity music mode, when "Display in the microphone
            // dropdown menu" is on (Teams: right after noise suppression,
            // its switch row, "Recommended for studio environment." 30
            // down, then 10 before the divider).
            Item {
                visible: root.musicInFlyout && root.showEffects
                width: 268; height: 46
                Text {
                    y: 8.67; height: 18.67
                    verticalAlignment: Text.AlignVCenter
                    text: qsTr("High fidelity music mode")
                    font.family: root.th.font; font.pixelSize: 14
                    color: root.th.text
                }
                Rectangle {
                    x: 268 - 40.3; y: 8; width: 40; height: 20; radius: 10
                    color: root.musicMode ? (mmHover.hovered ? root.th.brandHover : root.th.brandFill) : "transparent"
                    border.color: root.musicMode ? "transparent" : root.th.textStrong
                    Rectangle {
                        width: 14; height: 14; radius: 7
                        anchors.verticalCenter: parent.verticalCenter
                        x: root.musicMode ? parent.width - width - 3 : 3
                        color: root.musicMode ? root.th.hc("white", "#000000") : root.th.textStrong
                    }
                    HoverHandler { id: mmHover; cursorShape: Qt.PointingHandCursor }
                    TapHandler {
                        onTapped: {
                            // As the pane: music mode on turns noise
                            // suppression off; off brings it back.
                            const on = !root.musicMode
                            if (on) { settingsBackend.setSetting("noiseSuppressionBeforeMusic", root.noiseSuppression ? "on" : "off"); root.noiseSuppression = false; callBackend.setNoiseSuppression(false) }
                            root.musicMode = on
                            callBackend.setMusicMode(on, settingsBackend.setting("musicModeEcho") !== "off")
                            if (!on) { root.noiseSuppression = settingsBackend.setting("noiseSuppressionBeforeMusic") !== "off"; callBackend.setNoiseSuppression(root.noiseSuppression) }
                        }
                    }
                    Accessible.role: Accessible.CheckBox
                    Accessible.name: qsTr("High fidelity music mode")
                    Accessible.checked: root.musicMode
                }
                Text {
                    y: 30; width: 268; height: 16
                    text: qsTr("Recommended for studio environment.")
                    font.family: root.th.font; font.pixelSize: 12
                    color: root.th.textStrong
                }
            }
            // 10 before the divider (under the radios, measured on winpc
            // 2026-11-19; under the music mode row too).
            Item { visible: root.showEffects; width: 268; height: 10 }
            Rectangle { visible: root.showEffects; width: 268; height: 1 / Screen.devicePixelRatio; color: root.th.divider }
            Item { width: 268; height: 13.3 }
            // More audio settings (a subtle button at the content's edge).
            Item {
                width: 268; height: 31
                Text {
                    anchors.verticalCenter: parent.verticalCenter
                    text: qsTr("More audio settings")
                    font.family: root.th.font; font.pixelSize: 14
                    color: masHover.hovered ? root.th.text : root.th.textStrong
                }
                HoverHandler { id: masHover; cursorShape: Qt.PointingHandCursor }
                TapHandler { onTapped: { root.close(); root.moreAudioSettings() } }
                Accessible.role: Accessible.Button
                Accessible.name: qsTr("More audio settings")
            }
        }
    }

    component Label12: Text {
        width: 268; height: 16; verticalAlignment: Text.AlignVCenter
        font.family: root.th.font; font.pixelSize: 12
        color: root.th.text
    }
    // One device: Teams' radio (20 px, brand when chosen, #616161 not) and
    // its name wrapping at 234 px, 5 px down; rows are the text plus 10.
    component DeviceRow: Item {
        id: dr
        property string name
        property bool chosen: false
        signal picked()
        width: 268; height: Math.max(24.3, label.contentHeight) + 10
        FluentIcon { x: -2; y: 6; name: dr.chosen ? "radio-on-20" : "radio-off-20"; size: 20; color: dr.chosen ? root.th.brand : root.th.textSecondary }
        Text {
            id: label
            x: 26; y: 5; width: 234
            wrapMode: Text.Wrap
            textFormat: Text.PlainText
            text: dr.name
            font.family: root.th.font; font.pixelSize: 14; lineHeight: 20; lineHeightMode: Text.FixedHeight
            color: dr.chosen ? root.th.text : root.th.textSecondary
        }
        HoverHandler { cursorShape: Qt.PointingHandCursor }
        TapHandler { onTapped: dr.picked() }
        Accessible.role: Accessible.RadioButton
        Accessible.name: dr.name
        Accessible.checked: dr.chosen
    }
}
