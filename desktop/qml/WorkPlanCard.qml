pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls.Basic

// A day's work plan, opened by its button in the calendar's day headers
// (Teams on the web, 2026-12-09 and 2026-12-10): 336 wide; your 24 px
// picture at 16,10 and the place (12 #616161) at 48,14, the Work hours and
// location gear (24 px) at 296,10; the place ▾ at 16,42 (32 tall, radius 8,
// its glyph in brand, the name 16/600 #242424 at 46, a #707070 chevron);
// the hours 14 #616161 at 46,74; who's in the office under a #F0F0F0 line;
// More in Places (14/600 #4F52B2) under a #E0E0E0 line, 44 tall. Made by
// CalendarView the first time a day's plan opens.
Item {
    id: card
    /// The window's theme, the calendar (CalendarView) and the chat and
    /// app backends (its creator passes them in).
    property Theme th
    property var view
    property var chat
    property var app
    /// "People in office" unfolded (Teams keeps the fold until it reloads).
    property bool officeOpen: true
    readonly property alias pop: planCard
    /// Test hook (--cal-plan "after:<n>"): the after-hours menu's item n.
    function pickAfterForTest(i) { afterMenu.picked(i) }
    // The gear: a 24 px button with a tooltip.
    component GearButton: Rectangle {
        id: gb
        property Theme th
        property string tip
        signal clicked()
        width: 24; height: 24; radius: 4
        color: gbHover.hovered ? gb.th.rowHover : "transparent"
        FluentIcon { anchors.centerIn: parent; name: "settings-20"; size: 20; color: gb.th.onFill(gb, gb.th.textStrong) }
        HoverHandler { id: gbHover; cursorShape: Qt.PointingHandCursor }
        TapHandler { onTapped: gb.clicked() }
        ToolTip.visible: gbHover.hovered; ToolTip.text: tip; ToolTip.delay: 500
        Accessible.role: Accessible.Button
        Accessible.name: tip
        Accessible.onPressAction: clicked()
    }
    Popup {
        id: planCard
        property date day: new Date()
        property var seg: null
        /// Colleagues planned in the office that day (null while asked).
        property var colleagues: null
        /// The day's start the colleagues were asked for.
        property string askedFor: ""
        function openFor(d, s, item) {
            day = d; seg = s; colleagues = null
            // The day in the plan's own offset and zone, as Places asks.
            const st = (s && s.start) || "", off = st.length > 19 ? st.slice(19) : "Z", ds = st.slice(0, 10) || card.th.fmtDate(d, "yyyy-MM-dd")
            askedFor = ds + "T00:00:00.000" + off
            // (Today: who's in the office now; other days: their plans.)
            card.view.calendarAction("officeColleagues", JSON.stringify({ start: ds + "T00:00:00.000" + off, end: ds + "T23:59:59.999" + off, zone: (s && s.timeZone) || "UTC", today: card.view.sameDay(d, card.view.now) }))
            const p = item.mapToItem(card.view, 0, 0)
            x = Math.max(8, Math.min(card.view.width - width - 8, p.x + item.width + 8)); y = p.y - 8
            open()
        }
        readonly property string place: card.view.planName(seg) === qsTr("Add work location") ? qsTr("No location") : card.view.planName(seg)
        width: 336; padding: 0
        background: FluentSurface { depth: 16; radius: 4; color: card.th.menu }
        contentItem: Item {
                id: body
            implicitHeight: footer.y + footer.height
            // (Today's card sits 6 lower and its office line at 112, also
            // before the day's hours (07:23 PT); after the day's hours it
            // adds "No location / After working hours" under the hours,
            // joined by a #E0E0E0 line at 25 from 80 to 114, and the
            // office line moves to 187: Teams on the web, OST Test 2,
            // 2026-12-09 23:58 PT and 2026-12-10 07:23 PT.)
            readonly property real lift: liveDay ? 6 : 0
            /// Where you are now (the me control's work location: Office,
            /// Remote or ""), which the after-hours line shows and sets.
            readonly property string now: card.app ? String(card.app.myWorkLocation || "") : ""
            /// (In the office after hours: "Checked-in here" under the line, 24 more.)
            readonly property bool checkedIn: afterHours && now === "Office"
            readonly property real ruleY: afterHours ? 187 + (checkedIn ? 24 : 0) : liveDay ? 112 : 108
            Avatar { x: 16; y: 10 + body.lift; size: 24; name: card.view.me.name || ""; photoId: "me" }
            Text { x: 48; y: 14 + body.lift; textFormat: Text.PlainText; text: body.liveDay && body.now === "Office" ? qsTr("In office") : body.liveDay && body.now === "Remote" ? qsTr("Working remotely") : card.view.planStatus(planCard.seg) || planCard.place; font.family: card.th.font; font.pixelSize: 12; color: card.th.textSecondary }
            GearButton { th: card.th; x: 296; y: 10 + body.lift; tip: qsTr("Work hours and location settings"); onClicked: { planCard.close(); card.view.openOutlookCommand(["Calendar settings", "Work hours and location"]) } }
            Rectangle {
                id: planPick
                x: 16; y: 42 + body.lift; height: 32; radius: 8
                width: ppRow.implicitWidth + 8
                color: ppH.hovered ? card.th.rowHover : card.th.menu
                Row {
                    id: ppRow
                    anchors.verticalCenter: parent.verticalCenter; spacing: 10
                    FluentIcon { anchors.verticalCenter: parent.verticalCenter; name: !planCard.seg ? "" : planCard.seg.type === "Office" ? "building-20" : planCard.seg.type === "Remote" ? "home-20" : "location-off-20"; size: 20; color: card.th.brand }
                    Row {
                        spacing: 4
                        Text { textFormat: Text.PlainText; text: planCard.place; font.family: card.th.font; font.pixelSize: 16; font.weight: Font.DemiBold; color: card.th.text }
                        FluentIcon { anchors.verticalCenter: parent.verticalCenter; name: "chevron-down-20"; size: 20; color: card.th.pick("#707070", "#ADADAD", "#FFFFFF") }
                    }
                }
                HoverHandler { id: ppH; cursorShape: Qt.PointingHandCursor }
                TapHandler { onTapped: planMenu.openFor(planPick) }
                Accessible.role: Accessible.ComboBox
                Accessible.name: card.th.fmtDate(planCard.day, "ddd M/d/yyyy") + ", " + qsTr("work location %1").arg(planCard.place)
            }
            Text {
                x: 46; y: body.afterHours ? 87.5 : 74 + body.lift
                textFormat: Text.PlainText
                text: planCard.seg ? card.th.time(new Date(planCard.seg.start)) + " - " + card.th.time(new Date(planCard.seg.end)) : ""
                font.family: card.th.font; font.pixelSize: 14; color: card.th.textSecondary
            }
            Rectangle { visible: body.afterHours; x: 25; y: 80; width: 1; height: 34; color: card.th.pick("#E0E0E0", "#3D3D3D", "#FFFFFF") }
            // After the day's hours: where you are now (its menu as
            // the day's, which set the me control's work location: Teams on
            // the web, 2026-12-12 01:02 UTC: a forced presence location to
            // the day's end).
            Rectangle {
                id: afterPick
                visible: body.afterHours
                x: 16; y: 123; height: 32; radius: 8
                width: apRow.implicitWidth + 8
                color: apH.hovered ? card.th.rowHover : card.th.menu
                Row {
                    id: apRow
                    anchors.verticalCenter: parent.verticalCenter; spacing: 10
                    FluentIcon { anchors.verticalCenter: parent.verticalCenter; name: body.now === "Office" ? "building-20" : body.now === "Remote" ? "home-20" : "location-off-20"; size: 20; color: card.th.brand }
                    Row {
                        spacing: 4
                        Text { textFormat: Text.PlainText; text: body.now === "Office" ? qsTr("Office") : body.now === "Remote" ? qsTr("Remote") : qsTr("No location"); font.family: card.th.font; font.pixelSize: 16; font.weight: Font.DemiBold; color: card.th.text }
                        FluentIcon { anchors.verticalCenter: parent.verticalCenter; name: "chevron-down-20"; size: 20; color: card.th.pick("#707070", "#ADADAD", "#FFFFFF") }
                    }
                }
                HoverHandler { id: apH; cursorShape: Qt.PointingHandCursor }
                TapHandler { onTapped: afterMenu.openFor(afterPick) }
                Accessible.role: Accessible.ComboBox
                Accessible.name: qsTr("After working hours, work location %1").arg(body.now === "Office" ? qsTr("Office") : body.now === "Remote" ? qsTr("Remote") : qsTr("No location"))
            }
            Text {
                visible: body.afterHours
                x: 46; y: 155
                textFormat: Text.PlainText; text: qsTr("After working hours")
                font.family: card.th.font; font.pixelSize: 14; color: card.th.textSecondary
            }
            // "Checked-in here" (10/600 #616161 on #F0F0F0, 16 tall, round)
            // 27 under it while you're in the office.
            Rectangle {
                visible: body.checkedIn
                x: 46; y: 182; height: 16; radius: 8
                width: ciText.implicitWidth + 12
                color: card.th.pick("#F0F0F0", "#3D3D3D", "#000000")
                border.width: card.th.highContrast ? 1 : 0; border.color: card.th.text
                Text {
                    id: ciText
                    anchors.centerIn: parent
                    textFormat: Text.PlainText; text: qsTr("Checked-in here")
                    font.family: card.th.font; font.pixelSize: 10; font.weight: Font.DemiBold; color: card.th.textSecondary
                }
            }
            // Who's in the office, under a #F0F0F0 line at 108 (Teams
            // on the web, OST Test 2 seeing OST Tests 1 and 3,
            // 2026-12-10). Nobody (or still asking): 57 tall, the
            // people glyph (#707070) at 16 and the line (14 #707070)
            // at 48: "No colleagues in office" today (also after
            // the day's hours), "No colleagues planned in office"
            // on other days. Another day: "Planned to be in office"
            // (14 #242424) at 16, 13 under the line, and their 32 px
            // pictures in 48 px cells every 50 from 16, 37 under it
            // (97 tall). Today: a "People in office" toggle (324 x
            // 44 at 6, 3 under the line: a chevron at 16, the label
            // 14/600 #242424 at 48), then the same at 18, 47 and 71
            // under the line, the pictures with their presence (133
            // tall); folded (49 tall) the chevron points right and
            // their pictures (27 px with a 1 px white ring) end at
            // 318, 10.5 under the line. The fold lasts while OST
            // runs, as Teams keeps it.
            Rectangle { y: body.ruleY; width: 336; height: 1; color: card.th.pick("#F0F0F0", "#333333", "#FFFFFF") }
            readonly property bool liveDay: card.view.sameDay(planCard.day, card.view.now)
            readonly property bool afterHours: liveDay && !!planCard.seg && !!planCard.seg.end && card.view.now > new Date(planCard.seg.end)
            readonly property var people: afterHours ? [] : (planCard.colleagues || [])
            /// Today: "In office" (checked in or set by hand) and
            /// "Planned to be in office"; other days the plan's one.
            readonly property var groups: !liveDay ? [{ title: qsTr("Planned to be in office"), people: people }]
                : [{ title: qsTr("In office"), people: people.filter(p => !!p.confirmed) },
                   { title: qsTr("Planned to be in office"), people: people.filter(p => !p.confirmed) }].filter(g => g.people.length > 0)
            /// (A group: its heading, 24, then six pictures to a row, 50
            /// apart; groups 8 apart.)
            readonly property real groupsHeight: groups.reduce((h, g) => h + 24 + Math.max(1, Math.ceil(g.people.length / 6)) * 50 - 2, 0) + Math.max(0, groups.length - 1) * 8
            readonly property real officeHeight: people.length === 0 ? 57 : liveDay && !card.officeOpen ? 49 : (liveDay ? 47 : 13) + groupsHeight + (liveDay ? 14 : 12)
            readonly property var presences: {
                const out = {}
                try { const m = JSON.parse(card.chat.peoplePresenceJson || "{}"); for (const k in m) out[k.toLowerCase()] = m[k] } catch (e) {}
                return out
            }
            onPeopleChanged: if (liveDay && people.length) card.chat.loadPresences(JSON.stringify(people.map(x => x.mri).filter(m => !!m)))
            Row {
                visible: body.people.length === 0
                x: 16; y: body.ruleY + 17; spacing: 12
                FluentIcon { anchors.verticalCenter: parent.verticalCenter; name: "people-20"; size: 20; color: card.th.pick("#707070", "#ADADAD", "#FFFFFF") }
                Text {
                    anchors.verticalCenter: parent.verticalCenter
                    width: 336 - 48 - 16; elide: Text.ElideRight
                    textFormat: Text.PlainText
                    text: planCard.colleagues === null ? qsTr("Loading…")
                        : body.liveDay ? qsTr("No colleagues in office")
                        : qsTr("No colleagues planned in office")
                    font.family: card.th.font; font.pixelSize: 14; color: card.th.pick("#707070", "#ADADAD", "#FFFFFF")
                }
            }
            Rectangle {
                id: officeToggle
                visible: body.people.length > 0 && body.liveDay
                x: 6; y: body.ruleY + 3; width: 324; height: 44; radius: 4
                color: otH.hovered ? card.th.rowHover : "transparent"
                FluentIcon { x: 10; y: 12; name: card.officeOpen ? "chevron-down-20" : "chevron-right-20"; size: 20; color: card.th.text }
                Text {
                    x: 42; y: 12; height: 20; verticalAlignment: Text.AlignVCenter
                    textFormat: Text.PlainText; text: qsTr("People in office")
                    font.family: card.th.font; font.pixelSize: 14; font.weight: Font.DemiBold; color: card.th.text
                }
                // (Folded: their pictures at the right.)
                Row {
                    visible: !card.officeOpen
                    anchors.right: parent.right; anchors.rightMargin: 12; y: 7.5
                    // (In the list's order, 23 apart, the later on top:
                    // Teams on the web, two people, 2026-12-10.)
                    spacing: -6
                    Repeater {
                        model: officeToggle.visible && !card.officeOpen ? body.people.slice(0, 3) : []
                        delegate: Rectangle {
                            id: pileFace
                            required property var modelData
                            width: 29; height: 29; radius: 14.5; color: card.th.menu
                            Avatar { anchors.centerIn: parent; size: 27; colorful: true; name: pileFace.modelData.name || ""; photoId: pileFace.modelData.mri || ("mail:" + (pileFace.modelData.address || "")) }
                        }
                    }
                }
                HoverHandler { id: otH; cursorShape: Qt.PointingHandCursor }
                TapHandler { onTapped: card.officeOpen = !card.officeOpen }
                activeFocusOnTab: true
                Keys.onReturnPressed: card.officeOpen = !card.officeOpen
                Keys.onSpacePressed: card.officeOpen = !card.officeOpen
                Rectangle { visible: officeToggle.activeFocus; anchors.fill: parent; radius: 4; color: "transparent"; border.width: 2; border.color: card.th.text }
                Accessible.role: Accessible.Button
                Accessible.name: qsTr("People in office")
                Accessible.checkable: true
                Accessible.checked: card.officeOpen
                Accessible.onPressAction: card.officeOpen = !card.officeOpen
            }
            // Their pictures by group: today those checked in (or set
            // by hand) first, then those only planned; other days one
            // group. Each: its heading (14 #242424, 20 tall), then 48 px
            // cells 24 under it, six to a row, more rows 50 apart.
            Column {
                id: officeGroups
                visible: body.people.length > 0 && (card.officeOpen || !body.liveDay)
                x: body.liveDay ? 18 : 16; y: body.ruleY + (body.liveDay ? 47 : 13); width: 300
                spacing: 8
                Repeater {
                    model: officeGroups.visible ? body.groups : []
                    delegate: Column {
                        id: grp
                        required property var modelData
                        width: 300; spacing: 4
                        Text {
                            height: 20; verticalAlignment: Text.AlignVCenter
                            textFormat: Text.PlainText; text: grp.modelData.title
                            font.family: card.th.font; font.pixelSize: 14; color: card.th.text
                            Accessible.role: Accessible.Heading
                        }
                        Flow {
                            width: 300; spacing: 2
                            Repeater {
                                model: grp.modelData.people
                                delegate: Item {
                                    id: face
                                    required property var modelData
                                    width: 48; height: 48
                                    // (Hovering opens their card, clicking the full one.)
                                    Avatar {
                                        anchors.centerIn: parent; size: 32; colorful: true
                                        name: face.modelData.name || face.modelData.address || ""
                                        photoId: face.modelData.mri || ("mail:" + (face.modelData.address || ""))
                                        presence: body.liveDay ? (body.presences[String(face.modelData.mri || "").toLowerCase()] || "") : ""
                                        opensProfile: true
                                        Accessible.role: Accessible.Button
                                        Accessible.name: qsTr("Opens card for %1").arg(name)
                                    }
                                }
                            }
                        }
                    }
                }
            }
            Rectangle { y: body.ruleY + body.officeHeight; width: 336; height: 1; color: card.th.pick("#E0E0E0", "#3D3D3D", "#FFFFFF") }
            Item {
                id: footer
                // (The line is its top edge, as Teams' footer border: 44 with it.)
                y: body.ruleY + body.officeHeight; width: 336; height: 44
                Row {
                    anchors.centerIn: parent; spacing: 4
                    FluentIcon { anchors.verticalCenter: parent.verticalCenter; name: "building-20"; size: 16; color: card.th.pick("#4F52B2", "#7F85F5", "#1AEBFF") }
                    Text {
                        text: qsTr("More in Places"); font.family: card.th.font; font.pixelSize: 14; font.weight: Font.DemiBold; color: card.th.pick("#4F52B2", "#7F85F5", "#1AEBFF")
                    }
                }
                HoverHandler { cursorShape: Qt.PointingHandCursor }
                TapHandler { onTapped: { planCard.close(); card.app.openExternal("https://places.cloud.microsoft/") } }
                Accessible.role: Accessible.Link; Accessible.name: qsTr("More in Places")
            }
        }
    }
    MenuPopup {
        id: afterMenu
        function openFor(item) { parent = item; x = 0; y = item.height + 2; open() }
        items: [{ label: qsTr("Office"), icon: "building-20" }, { label: qsTr("Remote"), icon: "home-20" }, { separator: true }, { label: qsTr("Set out of office"), icon: "location-off-20", iconColor: "#C239B3" }]
        onPicked: i => {
            planCard.close()
            if (i === 3) card.view.openOutOfOffice(planCard.day, planCard.seg)
            else if (card.app) card.app.setWorkLocationToday(i === 0 ? "Office" : "Remote")
        }
    }
    MenuPopup {
        id: planMenu
        function openFor(item) { parent = item; x = 0; y = item.height + 2; open() }
        items: [{ label: qsTr("Office"), icon: "building-20" }, { label: qsTr("Remote"), icon: "home-20" }, { separator: true }, { label: qsTr("Set out of office"), icon: "location-off-20", iconColor: "#C239B3" }]
        onPicked: i => {
            var seg = planCard.seg
            planCard.close()
            if (i === 3) { card.view.openOutOfOffice(planCard.day, planCard.seg); return }
            if (!seg) return
            // (Shown at once; the plan is read again once it's saved.)
            var type = i === 0 ? "Office" : "Remote"
            card.view.workPlan = card.view.workPlan.map(p => p.id === seg.id && p.start === seg.start ? Object.assign({}, p, { type: type }) : p)
            card.view.calendarAction("setWorkLocation", JSON.stringify({ segment: seg, type: type, start: card.view.rangeStartIso }))
        }
    }
}
