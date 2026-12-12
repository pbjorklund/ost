pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls.Basic

// The work plan's set-up, opened by a day's work plan button while none of
// your work days has a location yet (Teams on the web, OST Test 3,
// 2026-12-10). 330 wide, white, radius 8, a beak on its left by the button
// (11.3 right of it, 2 under its top):
// - "Which days do you usually go to the office?" (14/600 #616161, centred
//   in 300 at 15) over your work days' chips: 40 x 38 ellipses every 52
//   from 41, a 1 px brand border and the day's letter (14 brand), filled
//   brand with a white letter once picked;
// - "I work fully remotely": a 16 px box (1 px #616161, radius 2; #4F52B2
//   with a white check when ticked) at 43, its label (14, #616161, #242424
//   ticked) at 67, 32 tall. Ticking it clears the days; picking a day
//   clears it.
// Nothing picked: the question at 53.5, the chips at 88.5, the box at
// 138.5, 200 tall. Fully remote: the question at 39, the chips at 74, the
// box at 124 and Set plan under it (186, its right edge at 315), 233 tall.
// A day picked: "Where are you usually in on office days?" (14/600 #616161,
// centred in 260 at 35) at 128 and the building box (300 x 32 at 17, 157:
// a #B3B3B3 underline, "Search for a building", a chevron at 287) over the
// box at 201, 248 tall; with a place picked, Set plan and Add more
// locations (32 tall at 263, 12 apart, right edge 315), 310 tall.
// The building list (300 wide, 2 under the box, radius 4): "No buildings
// found" (14 #242424, 32 tall at 4), a line, "Other Locations" (12/600
// #616161) at 49 and Office (a 28 px #EBF3FC circle with a #0078D4
// building at 32, the name 14 #242424 at 66, a check at 10 once picked)
// at 81, 42 tall; 127 tall.
// Add more locations turns it into a 350 x 502 review: Outlook's empty
// calendar picture (120 x 110 at 115, 15), "Where are you in on office
// days?" (16/600, centred in 320 at 15, 129), "Add locations and review
// your plan" (12, centred in 280 at 35, 155), then each work day in a
// 290 x 219 box at 30, 191 (1 px #D1D1D1, radius 8), 42 apart from 198: its
// letter (14 #616161) at 43, the place's glyph (18 brand) 8 after it and
// its place box (215 x 32, a #D1D1D1 underline, the name 14 #242424 at 12,
// a chevron at 190) 25 after that; Confirm (32 tall) at 455, right edge
// 320. A place box lists its place (checked) over "Other Locations" and
// the other one (Remote: a #CDEDF4 circle with a #005669 house), 215 x 135.
// Set plan saves the picked days as Office and the rest as Remote (fully
// remote: every day Remote); Confirm saves the review's places. No request
// goes out before either.
Popup {
    id: root
    /// The window's theme (its creator passes it in).
    property Theme th
    /// Your recurring work days (the `recurringPlan` action's days).
    property var days: []
    /// The day the week starts on (0 Sunday), to order the chips.
    property int weekStart: 0
    /// Set plan or Confirm: {Monday: "Office", Tuesday: "Remote", …}.
    signal setPlan(var kinds)

    // (Picked weekday names, the fully remote box, whether a place was
    // picked, the review page and its places.)
    property var picked: ({})
    property bool remote: false
    property bool placeChosen: false
    property bool review: false
    property var kinds: ({})

    readonly property var dayNames: ["Sunday", "Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday"]
    /// The work days in week order: [{name, index}].
    /// (A day with split hours has two segments: one chip.)
    readonly property var weekDays: (days || []).map(d => ({ name: d.day, index: dayNames.indexOf(d.day) }))
        .filter((d, i, all) => d.index >= 0 && all.findIndex(x => x.name === d.name) === i)
        .sort((a, b) => (a.index - weekStart + 7) % 7 - (b.index - weekStart + 7) % 7)
    readonly property bool anyPicked: Object.keys(picked).some(k => picked[k])
    readonly property bool blank: !anyPicked && !remote
    /// The chips centred in 300 at 15, 12 apart (Teams' five: 41, 93…);
    /// six or seven work days close the gaps to fit.
    readonly property real chipGap: weekDays.length > 1 ? Math.min(12, (300 - weekDays.length * 40) / (weekDays.length - 1)) : 12
    readonly property real chipX0: 15 + (300 - weekDays.length * 40 - Math.max(0, weekDays.length - 1) * chipGap) / 2

    function letter(name) { return Qt.locale().standaloneDayName(dayNames.indexOf(name), Locale.NarrowFormat) }
    function openFor(item) {
        picked = ({}); remote = false; placeChosen = false; review = false; kinds = ({})
        const p = item.mapToItem(parent, 0, 0)
        x = Math.max(8, Math.min(parent.width - width - 8, p.x + item.width + 11.3))
        y = Math.max(8, Math.min(parent.height - 310 - 8, p.y + 2))
        open()
    }
    function toggleDay(name) {
        const p = Object.assign({}, picked)
        p[name] = !p[name]
        picked = p; remote = false
        if (!anyPicked) placeChosen = false
    }
    function toggleRemote() {
        remote = !remote
        if (remote) { picked = ({}); placeChosen = false }
    }
    /// The plan as the page 1 choices make it.
    function plannedKinds() {
        const k = {}
        for (const d of weekDays) k[d.name] = !remote && picked[d.name] ? "Office" : "Remote"
        return k
    }
    function save(k) { lastKinds = k; close(); setPlan(k) }
    /// The places of the last Set plan or Confirm.
    property var lastKinds: ({})
    /// A save failed: the review again with those places, to confirm.
    function retry(k, item) {
        openFor(item)
        kinds = Object.assign({}, k && Object.keys(k).length ? k : lastKinds)
        review = true
        x = Math.max(8, Math.min(x, parent.width - 350 - 8))
        y = Math.max(8, Math.min(y, parent.height - 502 - 8))
    }
    // (Test hooks: the building list, and Office picked from it.)
    function openBuildingsForTest() { buildings.open() }
    function chooseOfficeForTest() { placeChosen = true; buildings.close() }
    function showReview() {
        kinds = plannedKinds(); review = true
        // (The review is bigger: keep it inside the view.)
        x = Math.max(8, Math.min(x, parent.width - 350 - 8))
        y = Math.max(8, Math.min(y, parent.height - 502 - 8))
    }

    width: review ? 350 : 330
    height: review ? 502 : blank ? 200 : remote ? 233 : !placeChosen ? 248 : 310
    padding: 0
    modal: false
    focus: true
    closePolicy: Popup.CloseOnEscape | Popup.CloseOnPressOutside
    background: Item {
        // (The beak: a 16 px square turned 45°, centred on the left edge.)
        Rectangle { x: -8; y: 8; width: 16; height: 16; rotation: 45; color: root.th.menu; border.width: root.th.highContrast ? 1 : 0; border.color: root.th.text }
        FluentSurface { anchors.fill: parent; depth: 16; radius: 8; color: root.th.menu }
    }

    // A text centred in a band.
    component Heading: Text {
        id: hd
        property Theme th
        horizontalAlignment: Text.AlignHCenter
        textFormat: Text.PlainText; wrapMode: Text.WordWrap
        font.family: hd.th.font; font.pixelSize: 14; font.weight: Font.DemiBold; color: hd.th.textSecondary
    }
    // Set plan, Confirm (filled) and Add more locations (outlined).
    component PlanButton: Rectangle {
        id: pb
        property Theme th
        property string label
        property bool primary: true
        signal clicked()
        width: pbText.implicitWidth + 42; height: 32; radius: 2
        color: primary ? (pbTap.pressed ? pb.th.pick("#444791", "#444791", "#1AEBFF") : pbH.hovered ? pb.th.brandHover : pb.th.brandFill)
                       : (pbH.hovered ? pb.th.pick("#F5F5F5", "#3D3D3D", "#1AEBFF") : pb.th.menu)
        border.width: 1; border.color: primary ? color : pb.th.pick("#D1D1D1", "#666666", "#FFFFFF")
        Text {
            id: pbText
            anchors.centerIn: parent
            textFormat: Text.PlainText; text: pb.label
            font.family: pb.th.font; font.pixelSize: 14; font.weight: Font.DemiBold
            color: pb.primary ? pb.th.textOnBrand : pb.th.textSecondary
        }
        HoverHandler { id: pbH; cursorShape: Qt.PointingHandCursor }
        TapHandler { id: pbTap; onTapped: pb.clicked() }
        activeFocusOnTab: true
        Keys.onReturnPressed: clicked()
        Keys.onSpacePressed: clicked()
        Rectangle { visible: pb.activeFocus; anchors.fill: parent; anchors.margins: -3; radius: 4; color: "transparent"; border.width: 2; border.color: pb.th.text }
        Accessible.role: Accessible.Button
        Accessible.name: label
        Accessible.onPressAction: clicked()
    }
    // A place's round glyph (28 px) in the place lists.
    component PlaceGlyph: Rectangle {
        id: pg
        property Theme th
        property string kind: "Office"
        width: 28; height: 28; radius: 14
        color: kind === "Office" ? pg.th.pick("#EBF3FC", "#082338", "#000000") : pg.th.pick("#CDEDF4", "#00333F", "#000000")
        FluentIcon {
            anchors.centerIn: parent; size: 16
            name: parent.kind === "Office" ? "building-16-filled" : "home-16-filled"
            color: parent.kind === "Office" ? pg.th.pick("#0078D4", "#479EF5", "#1AEBFF") : pg.th.pick("#005669", "#4CB4D0", "#1AEBFF")
        }
    }
    // A row of a place list: the check (once picked) at 10, the glyph at
    // 32 and the name at 66, 42 tall.
    component PlaceRow: Rectangle {
        id: pr
        property Theme th
        property string kind: "Office"
        property bool checked: false
        property real glyphY: 6
        signal picked()
        height: 42; radius: 4
        color: prH.hovered || activeFocus ? pr.th.pick("#F5F5F5", "#3D3D3D", "#1AEBFF") : "transparent"
        FluentIcon { visible: pr.checked; x: 6; anchors.verticalCenter: parent.verticalCenter; name: "checkmark-16"; size: 16; color: pr.th.text }
        PlaceGlyph { x: 28; y: pr.glyphY; kind: pr.kind; th: pr.th }
        Text {
            x: 62; anchors.verticalCenter: parent.verticalCenter
            textFormat: Text.PlainText; text: pr.kind === "Office" ? qsTr("Office") : qsTr("Remote")
            font.family: pr.th.font; font.pixelSize: 14; color: pr.th.text
        }
        HoverHandler { id: prH; cursorShape: Qt.PointingHandCursor }
        TapHandler { onTapped: pr.picked() }
        activeFocusOnTab: true
        Keys.onReturnPressed: picked()
        Keys.onSpacePressed: picked()
        Accessible.role: Accessible.ListItem
        Accessible.name: pr.kind === "Office" ? qsTr("Office") : qsTr("Remote")
        Accessible.selected: checked
        Accessible.onPressAction: picked()
    }
    // The building / place box: an underlined field with a chevron.
    component PlaceBox: Rectangle {
        id: box
        property Theme th
        property string text
        property string placeholder
        signal activated()
        height: 32
        color: box.th.menu
        Rectangle { anchors.bottom: parent.bottom; width: parent.width; height: 1; color: box.activeFocus ? box.th.brand : box.th.pick("#B3B3B3", "#8A8A8A", "#FFFFFF") }
        Text {
            x: 12; anchors.verticalCenter: parent.verticalCenter; width: parent.width - 48; elide: Text.ElideRight
            textFormat: Text.PlainText; text: box.text || box.placeholder
            font.family: box.th.font; font.pixelSize: 14; color: box.text ? box.th.text : box.th.pick("#707070", "#ADADAD", "#FFFFFF")
        }
        FluentIcon { x: parent.width - 30; anchors.verticalCenter: parent.verticalCenter; name: "chevron-down-20"; size: 20; color: box.th.textSecondary }
        HoverHandler { cursorShape: Qt.PointingHandCursor }
        TapHandler { onTapped: box.activated() }
        activeFocusOnTab: true
        Keys.onReturnPressed: activated()
        Keys.onSpacePressed: activated()
        Keys.onDownPressed: activated()
        Accessible.role: Accessible.ComboBox
        Accessible.name: qsTr("List of buildings")
        Accessible.description: text
        Accessible.onPressAction: activated()
    }

    contentItem: Item {
        // ── page 1: which days ──────────────────────────────────────────
        Item {
            anchors.fill: parent
            visible: !root.review
            Heading { th: root.th;
                x: 15; y: root.blank ? 53.5 : 39; width: 300
                text: qsTr("Which days do you usually go to the office?")
            }
            Repeater {
                model: root.weekDays
                delegate: Rectangle {
                    id: chip
                    required property var modelData
                    required property int index
                    readonly property bool on: !!root.picked[modelData.name]
                    x: root.chipX0 + index * (40 + root.chipGap); y: root.blank ? 88.5 : 74
                    width: 40; height: 38; radius: 20
                    color: on ? root.th.brand : chipH.hovered ? root.th.brandTint : root.th.menu
                    border.width: 1; border.color: root.th.brand
                    Text {
                        anchors.centerIn: parent
                        textFormat: Text.PlainText; text: root.letter(chip.modelData.name)
                        font.family: root.th.font; font.pixelSize: 14; color: chip.on ? root.th.textOnBrand : root.th.brand
                    }
                    HoverHandler { id: chipH; cursorShape: Qt.PointingHandCursor }
                    TapHandler { onTapped: root.toggleDay(chip.modelData.name) }
                    activeFocusOnTab: true
                    Keys.onReturnPressed: root.toggleDay(modelData.name)
                    Keys.onSpacePressed: root.toggleDay(modelData.name)
                    Rectangle { visible: chip.activeFocus; anchors.fill: parent; anchors.margins: -3; radius: width / 2; color: "transparent"; border.width: 2; border.color: root.th.text }
                    Accessible.role: Accessible.CheckBox
                    Accessible.name: Qt.locale().standaloneDayName(chip.modelData.index, Locale.LongFormat)
                    Accessible.checkable: true
                    Accessible.checked: on
                    Accessible.onToggleAction: root.toggleDay(modelData.name)
                    Accessible.onPressAction: root.toggleDay(modelData.name)
                }
            }
            Heading { th: root.th;
                visible: root.anyPicked
                x: 35; y: 128; width: 260
                text: qsTr("Where are you usually in on office days?")
            }
            PlaceBox { th: root.th;
                id: buildingBox
                visible: root.anyPicked
                x: 17; y: 157; width: 300
                text: root.placeChosen ? qsTr("Office") : ""
                placeholder: qsTr("Search for a building")
                onActivated: buildings.open()
                Popup {
                    id: buildings
                    y: buildingBox.height + 2; width: 300; height: 127
                    padding: 0
                    background: FluentSurface { depth: 16; radius: 4; color: root.th.menu }
                    contentItem: Item {
                        Text {
                            x: 12; y: 4; height: 32; verticalAlignment: Text.AlignVCenter
                            textFormat: Text.PlainText; text: qsTr("No buildings found")
                            font.family: root.th.font; font.pixelSize: 14; color: root.th.text
                        }
                        Rectangle { x: 4; y: 42; width: 292; height: 1; color: root.th.divider }
                        Text {
                            x: 12; y: 49; height: 32; verticalAlignment: Text.AlignVCenter
                            textFormat: Text.PlainText; text: qsTr("Other Locations")
                            font.family: root.th.font; font.pixelSize: 12; font.weight: Font.DemiBold; color: root.th.textSecondary
                        }
                        PlaceRow { th: root.th;
                            x: 4; y: 81; width: 292
                            kind: "Office"; checked: root.placeChosen; glyphY: 8
                            onPicked: { root.placeChosen = true; buildings.close() }
                        }
                    }
                }
            }
            // I work fully remotely.
            Item {
                id: remoteRow
                x: 35; y: root.blank ? 138.5 : root.remote ? 124 : 201
                width: 170; height: 32
                Rectangle {
                    x: 8; y: 8; width: 16; height: 16; radius: 2
                    color: root.remote ? root.th.pick("#4F52B2", "#7F85F5", "#1AEBFF") : "transparent"
                    border.width: 1; border.color: root.remote ? color : root.th.textSecondary
                    FluentIcon { visible: root.remote; anchors.centerIn: parent; name: "checkmark-12"; size: 12; color: root.th.textOnBrand }
                }
                Text {
                    x: 32; anchors.verticalCenter: parent.verticalCenter
                    textFormat: Text.PlainText; text: qsTr("I work fully remotely")
                    font.family: root.th.font; font.pixelSize: 14; color: root.remote ? root.th.text : root.th.textSecondary
                }
                HoverHandler { cursorShape: Qt.PointingHandCursor }
                TapHandler { onTapped: root.toggleRemote() }
                activeFocusOnTab: true
                Keys.onSpacePressed: root.toggleRemote()
                Rectangle { visible: remoteRow.activeFocus; x: 6; y: 6; width: 20; height: 20; radius: 3; color: "transparent"; border.width: 2; border.color: root.th.text }
                Accessible.role: Accessible.CheckBox
                Accessible.name: qsTr("I work fully remotely")
                Accessible.checkable: true
                Accessible.checked: root.remote
                Accessible.onToggleAction: root.toggleRemote()
                Accessible.onPressAction: root.toggleRemote()
            }
            Row {
                visible: root.remote || root.placeChosen
                anchors.right: parent.right; anchors.rightMargin: 15
                y: root.remote ? 186 : 263
                spacing: 12
                PlanButton { th: root.th; label: qsTr("Set plan"); onClicked: root.save(root.plannedKinds()) }
                PlanButton { th: root.th; visible: !root.remote; primary: false; label: qsTr("Add more locations"); onClicked: root.showReview() }
            }
        }

        // ── page 2: review the plan ─────────────────────────────────────
        Item {
            anchors.fill: parent
            visible: root.review
            Image {
                x: 115; y: 15; width: 120; height: 110
                source: root.review ? "../assets/illustrations/empty-calendar-" + (root.th.dark || root.th.highContrast ? "d" : "l") + ".svg" : ""
                sourceSize: Qt.size(220, 220)
                fillMode: Image.PreserveAspectFit
                Accessible.ignored: true
            }
            Heading { th: root.th;
                x: 15; y: 129; width: 320
                font.pixelSize: 16
                text: qsTr("Where are you in on office days?")
            }
            Text {
                x: 35; y: 155; width: 280
                horizontalAlignment: Text.AlignHCenter
                textFormat: Text.PlainText; wrapMode: Text.WordWrap
                text: qsTr("Add locations and review your plan")
                font.family: root.th.font; font.pixelSize: 12; color: root.th.textSecondary
            }
            Rectangle {
                x: 30; y: 191; width: 290; height: 219; radius: 8
                color: "transparent"; border.width: 1; border.color: root.th.pick("#D1D1D1", "#666666", "#FFFFFF")
                Flickable {
                    anchors.fill: parent; anchors.margins: 1
                    clip: true
                    contentHeight: reviewRows.height + 14
                    boundsBehavior: Flickable.StopAtBounds
                    Column {
                        id: reviewRows
                        y: 6
                        spacing: 10
                        Repeater {
                            model: root.review ? root.weekDays : []
                            delegate: Item {
                                id: rr
                                required property var modelData
                                readonly property string kind: root.kinds[modelData.name] || "Remote"
                                width: 288; height: 32
                                Text {
                                    id: rrLetter
                                    x: 12; y: 5
                                    textFormat: Text.PlainText; text: root.letter(rr.modelData.name)
                                    font.family: root.th.font; font.pixelSize: 14; color: root.th.textSecondary
                                }
                                FluentIcon {
                                    id: rrGlyph
                                    x: rrLetter.x + rrLetter.implicitWidth + 8; y: 5.5
                                    name: rr.kind === "Office" ? "building-20" : "home-20"; size: 18; color: root.th.brand
                                }
                                PlaceBox { th: root.th;
                                    id: rrBox
                                    x: rrGlyph.x + 25; width: 215
                                    text: rr.kind === "Office" ? qsTr("Office") : qsTr("Remote")
                                    color: root.th.menu
                                    onActivated: rrList.open()
                                    Accessible.name: qsTr("%1: list of buildings").arg(Qt.locale().standaloneDayName(rr.modelData.index, Locale.LongFormat))
                                    Popup {
                                        id: rrList
                                        y: rrBox.height + 2; width: 215; height: 135
                                        padding: 0
                                        background: FluentSurface { depth: 16; radius: 4; color: root.th.menu }
                                        contentItem: Item {
                                            function pick(k) {
                                                const m = Object.assign({}, root.kinds)
                                                m[rr.modelData.name] = k
                                                root.kinds = m
                                                rrList.close()
                                            }
                                            PlaceRow { th: root.th; x: 4; y: 4; width: 207; kind: rr.kind; checked: true; onPicked: parent.pick(kind) }
                                            Rectangle { x: 4; y: 50; width: 207; height: 1; color: root.th.divider }
                                            Text {
                                                x: 12; y: 57; height: 32; verticalAlignment: Text.AlignVCenter
                                                textFormat: Text.PlainText; text: qsTr("Other Locations")
                                                font.family: root.th.font; font.pixelSize: 12; font.weight: Font.DemiBold; color: root.th.textSecondary
                                            }
                                            PlaceRow { th: root.th; x: 4; y: 89; width: 207; glyphY: 8; kind: rr.kind === "Office" ? "Remote" : "Office"; onPicked: parent.pick(kind) }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
            PlanButton { th: root.th;
                anchors.right: parent.right; anchors.rightMargin: 30
                y: 455
                label: qsTr("Confirm")
                onClicked: root.save(root.kinds)
            }
        }
    }
}
