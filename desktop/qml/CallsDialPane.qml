pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Controls.Basic

// The Calls app's left pane, as Teams 26304 draws it for ost-test1 (its
// DialpadContainer, calls-main-app's forwarding and device menus; its DOM
// measured over CDP on winpc 2026-11-27, y from the header's bottom):
// - "Type a name or number" (16 in, 18 down, 347.3 x 33.3, filled
//   #F0F0F0, radius 4, padding 12, the placeholder #424242) when PSTN
//   calling is allowed (Teams' isPstnCallingAllowed), else "Type a name";
// - with PSTN calling, the 12-key dial pad (Teams' keypad with "+" under
//   0): 60 x 60 keys from 63.7,66.3, 96 and 70 apart; digits 22.5/600
//   #4F52B2 6.8 in, letters 10/600 at 38.9; a key types into the box;
//   holding 0 for a second types "+";
// - Call (351.3 down, 347.3 x 32): enabled once someone is picked or
//   anything is typed; with no one picked it calls what's typed as a
//   phone number. Without PSTN calling ("Type a name", no keypad) Teams
//   does the same: its isCallButtonEnabled is `picked || typed` whatever
//   the policy (zl), and its onStartCall (Fl/Ll) sends the typed text to
//   startPstnCall as a 4: id with no policy check; Microsoft refuses it;
// - the dial pad's #F0F0F0 bottom border at 401.3, then "Parked calls"
//   (426 down, centred, 31.3 tall, padding 20, a #D1D1D1 edge) for an
//   Enterprise Voice user with a call park policy: Pick up a parked call;
// - at the bottom, 85.2 and 51.8 above the pane's end: the forwarding
//   menu ("Don't forward ▾", 33.3 tall) and the audio device menu
//   ("Custom Setup ▾", 35.8 tall): padding 6.7, 20 px glyph, #424242.
//   In a short window they stay under Parked calls and the pane scrolls.
Flickable {
    id: root
    clip: true
    contentWidth: width
    contentHeight: Math.max(height, deviceRow.y + deviceRow.height + 16)
    interactive: contentHeight > height
    boundsBehavior: Flickable.StopAtBounds
    ScrollBar.vertical: ScrollBar { policy: ScrollBar.AsNeeded }
    /// Where the keypad, Call and Parked calls end (the bottom rows keep
    /// below it).
    readonly property real stackBottom: (parkShown ? parkButton.y + parkButton.height : callButton.y + callButton.height) + 16
    /// People search results ([{id, name, mail, job_title}]).
    property var people: []
    /// Teams' calling settings (SettingsView's mt): callingPolicy, voice,
    /// delegation, attendant.
    property var mt: ({})
    /// Intelligent call delegation is on (Teams hides forwarding then).
    property bool attendantOn: false
    signal callPerson(string oid, string name)
    signal searchPeople(string query)
    signal openSettings(string id)
    signal unpark()

    readonly property var policy: mt.callingPolicy || {}
    readonly property bool pstn: policy.pstn === true
    /// The people picked (Teams' chips, {id, name, mail}); several make a
    /// group call (TASK-0630).
    property var chosen: []
    readonly property bool canCall: chosen.length > 0 || nameField.text.trim().length > 0
    /// How much taller the box is than one line (the keypad moves down).
    readonly property real grow: nameBox.height - 33.3

    // ---- Teams Phone lines (TASK-0631) ----
    // With another number to call from, or someone you take calls for,
    // Teams' Call is a split button (split-call-button, Calls app 26304):
    // the button calls from the shown tab's line, its menu lists the tab's
    // line, Call as myself, your other numbers, then the people you call
    // for. Calling from another number or for someone goes through Teams'
    // own calling stack, which no test account can show (none has a
    // second number or a delegator): OST lists those choices, unavailable.
    /// Your numbers to call from ([{telephoneNumber, isPrimary}],
    /// CallsView's).
    property var callFromLines: []
    // (The theme and the backend, looked up once.)
    readonly property Theme skin: theme
    readonly property var api: backend
    /// The people you take calls for ([{id, name}]).
    property var delegators: []
    /// The shown tab's number (a line's tab) or person (a delegator's).
    property string tabLine: ""
    property string tabDelegator: ""
    readonly property var primaryLine: callFromLines.find(l => l.isPrimary) || null
    readonly property var alternateLines: callFromLines.filter(l => !l.isPrimary)
    readonly property bool callAsShown: alternateLines.length > 0 || delegators.length > 0
    readonly property var currentLine: alternateLines.find(l => l.telephoneNumber === tabLine) || primaryLine
    readonly property var currentDelegator: delegators.find(d => d.id === tabDelegator) || null
    /// Teams' label: "Call as <person>" on their tab, "Call as myself:
    /// <number>" with other numbers, "Call as myself" for a delegate, else
    /// "Call".
    readonly property string callLabel: currentDelegator ? qsTr("Call as %1", "calling:kbq6hq65x").arg(currentDelegator.name)
        : alternateLines.length > 0 && currentLine ? qsTr("Call as myself: %1", "calling:kc5gg6duq").arg(currentLine.telephoneNumber)
        : delegators.length > 0 ? qsTr("Call as myself", "calling:kzp3sg5o") : qsTr("Call", "calling:ka2l734dq")
    /// The call goes from your own (primary) number.
    readonly property bool callFromSelf: !currentDelegator && (!currentLine || currentLine.isPrimary === true)
    /// The menu, in Teams' order: the tab's line, Call as myself (with
    /// your main number when you have others), your other numbers, a
    /// divider, the people you call for.
    readonly property var callAsItems: {
        var me = { name: root.api.userName, photo: root.api.userMri }
        var out = []
        var current = null
        for (var l of alternateLines) {
            var it = { label: qsTr("Call as myself: %1", "calling:kc5gg6duq").arg(l.telephoneNumber), avatar: me, enabled: false }
            if (currentLine && l.telephoneNumber === currentLine.telephoneNumber) current = it
            else out.push(it)
        }
        if (delegators.length > 0) out.push({ separator: true })
        for (var d of delegators) out.push({ label: qsTr("Call as %1", "calling:kbq6hq65x").arg(d.name), avatar: { name: d.name, photo: d.id }, enabled: false })
        out.unshift({ label: alternateLines.length > 0 && primaryLine ? qsTr("Call as myself: %1", "calling:kc5gg6duq").arg(primaryLine.telephoneNumber) : qsTr("Call as myself", "calling:kzp3sg5o"),
                      avatar: me, self: true })
        if (current) out.unshift(current)
        return out
    }
    function openCallAsForTest() { callAsMenu.open() }
    function closeCallAsForTest() { callAsMenu.close() }

    /// Call (Enter in the box too): from your own number only, unless
    /// `asSelf` (Call as myself picked from the menu).
    function startCall(asSelf) {
        if (!canCall || (!callFromSelf && asSelf !== true)) return
        if (chosen.length > 1) callBackend.callPeople(JSON.stringify(chosen.map(p => p.id)), chosen.map(p => p.name).join(", "))
        else if (chosen.length === 1) root.callPerson(chosen[0].id, chosen[0].name)
        else callBackend.callPhoneNumber(nameField.text)
        chosen = []
        nameField.text = ""
    }
    function pick(p) {
        if (!chosen.some(c => c.id === p.id)) chosen = chosen.concat([p])
        nameField.text = ""
        nameField.forceActiveFocus()
    }
    function unpick(i) { const c = chosen.slice(); c.splice(i, 1); chosen = c }
    /// A key typed into the box; a pointer press moves focus to the box,
    /// a keyboard press keeps it on the keypad (arrow keys go on).
    function press(k, fromKeyboard) {
        nameField.insert(nameField.cursorPosition, k)
        if (!fromKeyboard) nameField.forceActiveFocus()
    }
    function typeForTest(t) { nameField.text = t; chosen = [] }
    function pickForTest(p) { pick(p) }
    function pressForTest(k) { press(k) }
    function callForTest() { startCall() }
    function openForwardingForTest() { forwardRow.openMenu() }
    function openDevicesForTest() { deviceRow.openMenu() }
    function closeMenusForTest() { forwardMenu.close(); deviceMenu.close() }
    function pickForwardingForTest(i) { forwardMenu.picked(i) }
    function pickDeviceForTest(i) { deviceMenu.picked(i) }
    readonly property var forwardItemsForTest: forwardMenu.items
    readonly property var deviceItemsForTest: deviceMenu.items

    // Your dial plan, once signed in (Teams normalizes dialed numbers by
    // it); a call retries it if it hasn't loaded.
    Component.onCompleted: if (backend.signedIn) callBackend.prepareDialPad()
    Connections {
        target: backend
        function onSignedInChanged() { if (backend.signedIn) callBackend.prepareDialPad() }
    }

    // Teams' dial box: the people picked as chips (24 px picture, the
    // name 14/16 #424242, a 12 px dismiss; 8 apart), the input after them;
    // the box grows a line when they fill it (Teams on the web 26304).
    Rectangle {
        id: nameBox
        x: 16; y: 18; width: 347.3; height: Math.max(33.3, chipFlow.implicitHeight + 7.3); radius: 4
        color: root.skin.hc(root.skin.dark ? "#2E2E2E" : "#F0F0F0", "#000000")
        border.color: root.skin.highContrast ? root.skin.stroke : "transparent"
        Rectangle { anchors.bottom: parent.bottom; width: parent.width; height: 2; radius: 1; color: root.skin.brand; visible: nameField.activeFocus }
        Flow {
            id: chipFlow
            x: 12; y: root.chosen.length ? 3.65 : 0
            width: parent.width - 24
            spacing: 8
            Repeater {
                model: root.chosen
                Rectangle {
                    id: chip
                    required property var modelData
                    required property int index
                    // (measured: "OST Test 1" 124.2 wide; the picture 2 in,
                    // the name 8 after it, the dismiss 4 after the name, 6
                    // to the edge)
                    width: 2 + 24 + 8 + chipName.implicitWidth + 4 + 12 + 6; height: 26; radius: 4
                    color: root.skin.hc(root.skin.dark ? "#2E2E2E" : "#F0F0F0", "#000000")
                    Avatar { x: 2; anchors.verticalCenter: parent.verticalCenter; size: 24; name: chip.modelData.name; photoId: chip.modelData.id }
                    Text { id: chipName; x: 34; anchors.verticalCenter: parent.verticalCenter; textFormat: Text.PlainText; text: chip.modelData.name; font.family: root.skin.font; font.pixelSize: 14; color: root.skin.textStrong }
                    FluentIcon {
                        x: chipName.x + chipName.implicitWidth + 4; anchors.verticalCenter: parent.verticalCenter
                        name: "dismiss-12"; size: 12; color: root.skin.textStrong
                        TapHandler { onTapped: root.unpick(chip.index) }
                    }
                    Accessible.role: Accessible.Button
                    Accessible.name: qsTr("Remove %1").arg(chip.modelData.name)
                    Accessible.onPressAction: root.unpick(chip.index)
                }
            }
            TextInput {
                id: nameField
                width: root.chosen.length ? Math.max(60, contentWidth + 8) : chipFlow.width
                height: root.chosen.length ? 26 : 33.3
                verticalAlignment: TextInput.AlignVCenter
                font.family: root.skin.font; font.pixelSize: root.skin.base
                color: root.skin.text
                clip: true
                onTextEdited: if (text.trim().length > 1) searchDelay.restart()
                Keys.onReturnPressed: root.startCall()
                Keys.onEnterPressed: root.startCall()
                // Backspace in an empty box takes the last person off.
                Keys.onPressed: e => { if (e.key === Qt.Key_Backspace && text.length === 0 && root.chosen.length) { root.unpick(root.chosen.length - 1); e.accepted = true } }
                Text { visible: !nameField.text && !root.chosen.length; anchors.verticalCenter: parent.verticalCenter; text: root.pstn ? qsTr("Type a name or number") : qsTr("Type a name"); color: root.skin.textStrong; font: nameField.font }
                Accessible.name: root.pstn ? qsTr("Type a name or number") : qsTr("Type a name")
            }
        }
        TapHandler { onTapped: nameField.forceActiveFocus() }
        Timer { id: searchDelay; interval: 300; onTriggered: root.searchPeople(nameField.text.trim()) }
    }
    // Matches while typing.
    Rectangle {
        visible: nameField.activeFocus && nameField.text.trim().length > 1 && root.people.filter(p => !root.chosen.some(c => c.id === p.id)).length > 0
        z: 10
        x: 16; y: nameBox.y + nameBox.height + 2; width: nameBox.width
        height: Math.min(240, pplCol.implicitHeight + 8); radius: 8
        color: root.skin.menu
        border.color: root.skin.dividerSoft
        Column {
            id: pplCol
            x: 4; y: 4; width: parent.width - 8
            Repeater {
                model: root.people.filter(p => !root.chosen.some(c => c.id === p.id)).slice(0, 5)
                Rectangle {
                    id: hcPerson
                    required property var modelData
                    width: pplCol.width; height: 44; radius: root.skin.radius
                    color: ph.hovered ? root.skin.rowHover : "transparent"
                    Avatar { x: 8; anchors.verticalCenter: parent.verticalCenter; size: 28; name: parent.modelData.name; photoId: parent.modelData.id }
                    Column {
                        x: 46; anchors.verticalCenter: parent.verticalCenter
                        Text { textFormat: Text.PlainText; text: hcPerson.modelData.name; font.family: root.skin.font; font.pixelSize: root.skin.base; color: root.skin.onFill(hcPerson, root.skin.text) }
                        Text { textFormat: Text.PlainText; text: hcPerson.modelData.mail || hcPerson.modelData.job_title || ""; font.family: root.skin.font; font.pixelSize: root.skin.small; color: root.skin.onFill(hcPerson, root.skin.textSecondary) }
                    }
                    HoverHandler { id: ph; cursorShape: Qt.PointingHandCursor }
                    TapHandler { onTapped: root.pick(parent.modelData) }
                }
            }
        }
    }

    // The dial pad (Teams' 12 keys with "+" under 0).
    Item {
        id: keypad
        visible: root.pstn
        x: 0; y: 66.3 + root.grow; width: 379; height: 270
        Accessible.role: Accessible.Grouping
        Accessible.name: qsTr("Use arrow keys to navigate between numbers and press Enter or Space to select a number.")
        Repeater {
            id: keyRep
            model: [["1", ""], ["2", "ABC"], ["3", "DEF"], ["4", "GHI"], ["5", "JKL"], ["6", "MNO"], ["7", "PQRS"], ["8", "TUV"], ["9", "WXYZ"], ["*", ""], ["0", "+"], ["#", ""]]
            Rectangle {
                id: key
                required property var modelData
                required property int index
                readonly property bool longPressed: hold.fired
                x: 63.7 + (index % 3) * 96; y: Math.floor(index / 3) * 70
                width: 60; height: 60; radius: 4
                color: keyTap.pressed ? root.skin.selected : kh.hovered ? root.skin.rowHover : "transparent"
                activeFocusOnTab: true
                Text {
                    id: digit
                    anchors.horizontalCenter: parent.horizontalCenter
                    y: 6.8
                    textFormat: Text.PlainText
                    text: key.modelData[0]
                    // Teams' 22.5 px digits (pixel sizes are whole numbers
                    // here): 45 px drawn at half size.
                    font.family: root.skin.font; font.pixelSize: 45; font.weight: Font.DemiBold
                    scale: 0.5; transformOrigin: Item.Top
                    color: root.skin.onFill(key, root.skin.pick("#4F52B2", "#7F85F5", "#FFFFFF"))
                }
                Text {
                    anchors.horizontalCenter: parent.horizontalCenter
                    y: 38.9
                    textFormat: Text.PlainText
                    text: key.modelData[1]
                    font.family: root.skin.font; font.pixelSize: 10; font.weight: Font.DemiBold
                    color: root.skin.onFill(key, root.skin.pick("#4F52B2", "#7F85F5", "#FFFFFF"))
                }
                HoverHandler { id: kh; cursorShape: Qt.PointingHandCursor }
                // Holding 0 for a second types "+" (Teams' longKeyPressTimer).
                Timer {
                    id: hold
                    property bool fired: false
                    interval: 1000
                    onTriggered: { fired = true; root.press("+") }
                }
                TapHandler {
                    id: keyTap
                    onPressedChanged: {
                        if (key.modelData[0] !== "0") return
                        if (pressed) { hold.fired = false; hold.restart() } else hold.stop()
                    }
                    onTapped: { if (key.modelData[0] === "0" && hold.fired) { hold.fired = false; return } root.press(key.modelData[0]) }
                }
                Keys.onSpacePressed: root.press(key.modelData[0], true)
                Keys.onReturnPressed: root.press(key.modelData[0], true)
                Keys.onEnterPressed: root.press(key.modelData[0], true)
                Keys.onRightPressed: { const n = keyRep.itemAt(Math.min(11, key.index + 1)); if (n) n.forceActiveFocus() }
                Keys.onLeftPressed: { const n = keyRep.itemAt(Math.max(0, key.index - 1)); if (n) n.forceActiveFocus() }
                Keys.onDownPressed: { const n = keyRep.itemAt(Math.min(11, key.index + 3)); if (n) n.forceActiveFocus() }
                Keys.onUpPressed: { const n = keyRep.itemAt(Math.max(0, key.index - 3)); if (n) n.forceActiveFocus() }
                Accessible.role: Accessible.Button
                Accessible.name: key.modelData[0]
                Accessible.description: key.modelData[1]
            }
        }
    }

    Rectangle {
        id: callButton
        x: 16; y: (root.pstn ? 351.3 : 82) + root.grow; width: 347.3; height: 32; radius: 4
        // (Split, each part hovers on its own.)
        readonly property bool usable: root.canCall && root.callFromSelf
        color: "transparent"
        Rectangle {
            id: callMain
            width: root.callAsShown ? parent.width - 33 : parent.width; height: parent.height
            radius: 4; topRightRadius: root.callAsShown ? 0 : 4; bottomRightRadius: root.callAsShown ? 0 : 4
            color: callButton.usable ? (cbh.hovered ? root.skin.brandHover : root.skin.brandFill) : (root.skin.dark ? root.skin.hc("#2E2E2E", "#000000") : root.skin.hc("#F0F0F0", "#000000"))
            Row {
                anchors.centerIn: parent
                spacing: 6
                FluentIcon { anchors.verticalCenter: parent.verticalCenter; name: "call-20"; size: 20; color: root.skin.onFill(callMain, callButton.usable ? "white" : root.skin.disabled) }
                Text { text: root.callLabel; textFormat: Text.PlainText; font.family: root.skin.font; font.pixelSize: root.skin.base; font.weight: Font.DemiBold; color: root.skin.onFill(callMain, callButton.usable ? "white" : root.skin.disabled) }
            }
            HoverHandler { id: cbh; cursorShape: callButton.usable ? Qt.PointingHandCursor : Qt.ArrowCursor }
            TapHandler { enabled: callButton.usable; onTapped: root.startCall() }
            Accessible.role: Accessible.Button
            Accessible.name: root.callLabel
        }
        // Teams' split Call (split-call-button): the menu part, its
        // choices under it at the end ("below-end").
        Rectangle {
            id: callMenuPart
            visible: root.callAsShown
            x: parent.width - 32; width: 32; height: parent.height
            topRightRadius: 4; bottomRightRadius: 4
            color: root.canCall ? (cmh.hovered || callAsMenu.visible ? root.skin.brandHover : root.skin.brandFill) : (root.skin.dark ? root.skin.hc("#2E2E2E", "#000000") : root.skin.hc("#F0F0F0", "#000000"))
            FluentIcon { anchors.centerIn: parent; name: "chevron-down-20"; size: 20; color: root.skin.onFill(callMenuPart, root.canCall ? "white" : root.skin.disabled) }
            HoverHandler { id: cmh; cursorShape: root.canCall ? Qt.PointingHandCursor : Qt.ArrowCursor }
            TapHandler { enabled: root.canCall; onTapped: callAsMenu.visible ? callAsMenu.close() : callAsMenu.open() }
            Accessible.role: Accessible.Button
            Accessible.name: qsTr("More call options")
            MenuPopup {
                id: callAsMenu
                y: parent.height + 4
                x: parent.width - width
                items: root.callAsItems
                // (The avatars in the icons' column.)
                labelInset: 30
                onPicked: i => { if (root.callAsItems[i] && root.callAsItems[i].self) root.startCall(true) }
            }
        }
    }

    // Parked calls (Teams' UnparkCallButtonRenderer: an Enterprise Voice
    // user whose call park policy allows it), under a divider.
    readonly property bool parkShown: policy.park === true && policy.ev === true
    Rectangle { visible: root.parkShown; x: 16; y: callButton.y + 50; width: 347.3; height: 1; color: root.skin.pick("#F0F0F0", "#2E2E2E", "#FFFFFF") }
    Rectangle {
        id: parkButton
        visible: root.parkShown
        y: callButton.y + 74.7
        anchors.horizontalCenter: callButton.horizontalCenter
        width: parkText.implicitWidth + 40; height: 31.3; radius: 4
        color: pkh.hovered ? root.skin.rowHover : root.skin.input
        border.color: root.skin.stroke
        Text { id: parkText; anchors.centerIn: parent; text: qsTr("Parked calls"); font.family: root.skin.font; font.pixelSize: root.skin.base; font.weight: Font.DemiBold; color: root.skin.onFill(parkButton, root.skin.text) }
        HoverHandler { id: pkh; cursorShape: Qt.PointingHandCursor }
        TapHandler { onTapped: root.unpark() }
        Accessible.role: Accessible.Button
        Accessible.name: qsTr("Parked calls")
    }

    // ---- Forwarding (Teams' CallForwardingSettings quick menu) ----
    // Shown to a user who may forward (isForwardingAllowed) unless
    // Intelligent call delegation is on. The label is the current choice;
    // the menu lists Don't forward, Forward to voicemail, the call group
    // and delegates where they apply, then "Forward to <person>" for your
    // favourite targets, and More Settings (Settings ▸ Calls). Picking
    // forwards all calls there at once (Immediate), or stops forwarding.
    readonly property var redir: (mt.voice || {}).callRedirectionSettings || null
    readonly property var cf: (redir || {}).callForwardingSettings || {}
    readonly property bool forwardShown: !!redir && policy.forwarding === true && !root.attendantOn
    readonly property bool vmAllowed: policy.pstn === true && policy.allowVoicemail !== "AlwaysDisabled"
    readonly property string currentKey: cf.isEnabled === true ? ((cf.targetType === "SingleTarget" && cf.target) ? cf.target : (cf.targetType || "DoNothing")) : "DoNothing"
    readonly property var names: backend.peopleNamesJson ? JSON.parse(backend.peopleNamesJson) : ({})
    function targetName(t) {
        if ((t || "").startsWith("4:")) return JSON.parse(callBackend.phoneNumberCheck(t.slice(2))).display || t.slice(2)
        return names[t] || ""
    }
    readonly property var forwardOptions: {
        const out = [{ key: "DoNothing", label: qsTr("Don't forward") }]
        if (vmAllowed) out.push({ key: "Voicemail", label: qsTr("Forward to voicemail") })
        if (policy.allowCallGroups === true && policy.pstn === true && (((redir || {}).callGroupDetails || {}).targets || []).length > 0)
            out.push({ key: "Group", label: qsTr("Forwarding to call group") })
        const delegates = ((mt.delegation || {}).userDelegates || {}).delegates || []
        if (policy.allowDelegation === true && policy.pstn === true && delegates.some(d => d.isActive && (d.allowedActions || {}).receiveCalls))
            out.push({ key: "MyDelegates", label: qsTr("Forwarding to delegates") })
        // Favourite targets and the current one, without yourself, as your
        // policy allows (phone numbers, people).
        const me = backend.userMri
        const seen = {}
        ;(((redir || {}).favoriteTargets || {}).targets || []).concat(cf.target ? [cf.target] : []).forEach(t => {
            if (!t || seen[t] || t === me) return
            seen[t] = true
            var phone = t.startsWith("4:")
            if ((phone && policy.allowCallForwardingToPhone === true) || (!phone && policy.allowCallForwardingToUser === true))
                out.push({ key: t, target: true, label: qsTr("Forward to %1").arg(root.targetName(t) || t.replace(/^[0-9]+:(orgid:)?/, "")) })
        })
        return out
    }
    readonly property string forwardLabel: (forwardOptions.find(o => o.key === currentKey) || forwardOptions[0]).label
    onForwardOptionsChanged: {
        const want = forwardOptions.filter(o => o.target && !o.key.startsWith("4:") && !names[o.key]).map(o => o.key)
        if (want.length) backend.resolveNames(JSON.stringify(want))
    }
    function pickForward(o) {
        if (o.key === "DoNothing") settingsBackend.changeSetting("mt", "forwarding", JSON.stringify({ op: "forwardAllOff" }))
        else if (o.target) settingsBackend.changeSetting("mt", "forwarding", JSON.stringify({ op: "forwardAll", targetType: "SingleTarget", target: o.key }))
        else settingsBackend.changeSetting("mt", "forwarding", JSON.stringify({ op: "forwardAll", targetType: o.key }))
    }
    Rectangle {
        id: forwardRow
        visible: root.forwardShown
        x: 16; y: Math.max(root.height - 85.2, root.stackBottom); height: 33.3; radius: 4
        width: Math.min(300, forwardText.implicitWidth + 60.7)
        color: frh.hovered ? root.skin.rowHover : "transparent"
        function openMenu() { forwardMenu.open() }
        FluentIcon { x: 6.7; anchors.verticalCenter: parent.verticalCenter; name: "call-forward-20"; size: 20; color: root.skin.onFill(forwardRow, root.skin.textStrong) }
        Text {
            id: forwardText
            x: 36.7; anchors.verticalCenter: parent.verticalCenter
            width: Math.min(implicitWidth, 230); elide: Text.ElideRight
            textFormat: Text.PlainText
            text: root.forwardLabel
            font.family: root.skin.font; font.pixelSize: 14; color: root.skin.onFill(forwardRow, root.skin.textStrong)
        }
        FluentIcon { anchors.right: parent.right; anchors.rightMargin: 8; anchors.verticalCenter: parent.verticalCenter; name: "chevron-down-12"; size: 12; color: root.skin.onFill(forwardRow, root.skin.textStrong) }
        HoverHandler { id: frh; cursorShape: Qt.PointingHandCursor }
        TapHandler { onTapped: forwardRow.openMenu() }
        Accessible.role: Accessible.Button
        Accessible.name: root.forwardLabel
        MenuPopup {
            id: forwardMenu
            y: -height - 4
            perItemIcons: true
            items: [{ heading: qsTr("Forwarding") }]
                .concat(root.forwardOptions.map(o => ({ label: o.label, endCheck: o.key === root.currentKey })))
                .concat([{ separator: true }, { label: qsTr("More Settings"), icon: "settings-20" }])
            onPicked: i => {
                // Teams sets forwarding on every pick (an "Also ring" to
                // the same target becomes forwarding to it).
                const o = root.forwardOptions[i - 1]
                if (o) root.pickForward(o)
                else if (i === root.forwardOptions.length + 2) root.openSettings("calls")
            }
        }
    }

    // ---- Audio device (Teams' AudioDeviceSettings menu) ----
    // Teams' audio devices are cards with a microphone and a speaker; the
    // button names the one both are on, or "Custom Setup" (a gear) when
    // they're on different ones. The menu: "Audio Devices", the devices
    // (picking one sets both), Custom Setup (checked) while custom, and
    // Device settings (Settings ▸ Devices).
    property var audio: ({ inputs: [], outputs: [], groups: [] })
    property int deviceTick: 0
    function refreshDevices() { audio = JSON.parse(callBackend.audioDevices()) }
    readonly property string micNow: { deviceTick; audio; const m = settingsBackend.setting("micDevice"); return m && m !== "default" ? m : (audio.defaultInput || "") }
    readonly property string speakerNow: { deviceTick; audio; const s = settingsBackend.setting("speakerDevice"); return s && s !== "default" ? s : (audio.defaultOutput || "") }
    readonly property var groupNow: (audio.groups || []).find(g => g.mic === micNow && g.speaker === speakerNow) || null
    function groupLabel(g) { return g.internal ? qsTr("PC Mic and Speakers") : g.label }
    readonly property string deviceLabel: groupNow ? groupLabel(groupNow) : qsTr("Custom Setup")
    onVisibleChanged: if (visible) refreshDevices()
    Rectangle {
        id: deviceRow
        x: 16; y: Math.max(root.height - 51.8, root.stackBottom + 33.4); height: 35.8; radius: 4
        width: Math.min(300, deviceText.implicitWidth + 60.7)
        color: dvh.hovered ? root.skin.rowHover : "transparent"
        function openMenu() { root.refreshDevices(); deviceMenu.open() }
        FluentIcon { x: 6.7; anchors.verticalCenter: parent.verticalCenter; name: root.groupNow ? "headset-20" : "settings-20"; size: 20; color: root.skin.onFill(deviceRow, root.skin.textStrong) }
        Text {
            id: deviceText
            x: 36.7; anchors.verticalCenter: parent.verticalCenter
            width: Math.min(implicitWidth, 230); elide: Text.ElideRight
            textFormat: Text.PlainText
            text: root.deviceLabel
            font.family: root.skin.font; font.pixelSize: 14; color: root.skin.onFill(deviceRow, root.skin.textStrong)
        }
        FluentIcon { anchors.right: parent.right; anchors.rightMargin: 8; anchors.verticalCenter: parent.verticalCenter; name: "chevron-down-12"; size: 12; color: root.skin.onFill(deviceRow, root.skin.textStrong) }
        HoverHandler { id: dvh; cursorShape: Qt.PointingHandCursor }
        TapHandler { onTapped: deviceRow.openMenu() }
        Accessible.role: Accessible.Button
        Accessible.name: root.deviceLabel
        MenuPopup {
            id: deviceMenu
            y: -height - 4
            perItemIcons: true
            readonly property var groups: root.audio.groups || []
            items: [{ heading: qsTr("Audio Devices") }]
                .concat(groups.map(g => ({ label: root.groupLabel(g), endCheck: !!root.groupNow && root.groupNow.id === g.id })))
                .concat(root.groupNow ? [] : [{ label: qsTr("Custom Setup"), endCheck: true }])
                .concat([{ separator: true }, { label: qsTr("Device settings"), icon: "settings-20" }])
            onPicked: i => {
                const g = groups[i - 1]
                if (g) {
                    settingsBackend.setSetting("micDevice", g.mic)
                    settingsBackend.setSetting("speakerDevice", g.speaker)
                    root.deviceTick++
                } else if (i === items.length - 1) root.openSettings("devices")
            }
        }
    }
}
