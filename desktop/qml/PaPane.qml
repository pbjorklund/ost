pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Controls.Basic

// The Calls app's Intelligent call delegation pane (Teams 26304's
// calls-main-app CallsTabPAOnboardingContainer and its summary pane), the
// right-hand pane the History banner toggles:
// - Not set up: Teams' onboarding. The splash (the call delegation glyph
//   48 px at 32,69 under a 52 px header, "Set up intelligent call
//   delegation" 24/32, four feature rows 65 apart from 250 with a 36 px
//   circle at 32 and the text at 80, then Get started and Enable now),
//   then Voice (its language, saved when picked), Exemptions (VIPs: your
//   priority contacts, saved on Continue) and Review settings (how
//   external and internal calls are screened, follow-ups, the answered
//   call banner; "Enable and make a test call" / "Enable and complete
//   setup"). Enable now turns it on at once and shows what's configured.
//   Finishing marks Teams' paOnboardingCompleted (userPersonalSettings'
//   callingUserSettings).
// - Set up: its summary (on or off, the same choices, VIPs, More
//   settings in Settings ▸ Calls ▸ Intelligent call delegation).
Item {
    id: root
    /// The window's theme, typed (one context lookup for the whole file).
    readonly property Theme th: theme
    /// Teams' settings (SettingsView's synced: {props, mt}).
    property var props: ({})
    property var mt: ({})
    signal closed()
    signal openSettings(string id)

    readonly property var pol: mt.attendantPolicy || {}
    readonly property var s: mt.attendant || {}
    readonly property bool userChoice: pol.personalAttendant === "EnabledUserOverride"
    readonly property bool on: pol.personalAttendant === "Enabled" || (userChoice && s.isEnabled === true)
    readonly property bool completed: ((((props.userPersonalSettings || {}).callingUserSettings) || {}).paOnboardingCompleted) === true
    readonly property bool extChoice: pol.inboundFederatedCalls === "EnabledUserOverride" && pol.inboundPSTNCalls === "EnabledUserOverride"
    readonly property bool intChoice: pol.inboundInternalCalls === "EnabledUserOverride"
    readonly property bool followUps: pol.calendarBookings === "EnabledUserOverride"
    // The manual flags win, as in Settings ▸ Calls.
    readonly property string external: s.enableManualExternalCalls === true || !(s.enableInboundFederatedCalls === true || s.enableInboundPSTNCalls === true) ? "manual" : "automatic"
    readonly property string internal: s.enableManualInternalCalls === true || s.enableInboundInternalCalls !== true ? "manual" : "automatic"
    readonly property bool banner: s.enableScreeningNotification !== false

    /// splash | voice | exceptions | review | confirm (after Enable now) |
    /// congrats (after finishing) | summary.
    property string step: completed || on ? "summary" : "splash"
    property int reached: 0
    readonly property var steps: ["voice", "exceptions", "review"]
    // (A step's save error belongs to it, as in Teams: it goes when you
    // move to another step.)
    function go(st) { step = st; saveFailed = false; const i = steps.indexOf(st); if (i > reached) reached = i }
    function reset() { step = completed || on ? "summary" : "splash"; reached = 0; added = []; removed = []; saveFailed = false; enabling = ""; vipSaves = [] }

    function set(patch) { settingsBackend.changeSetting("mt", "attendant", JSON.stringify(patch)) }
    function markCompleted() { settingsBackend.changeSetting("prop", "userPersonalSettings", JSON.stringify({ callingUserSettings: { paOnboardingCompleted: true } })) }
    function screening(kind, v) {
        if (kind === "external") set({ enableInboundFederatedCalls: v === "automatic", enableInboundPSTNCalls: v === "automatic", enableManualExternalCalls: v !== "automatic" })
        else set({ enableInboundInternalCalls: v === "automatic", enableManualInternalCalls: v !== "automatic" })
    }
    // Turning it on: onboarding is marked done (and the done screen shown,
    // the test call placed) only once the save succeeded; a failed save
    // shows Teams' "We couldn't save your settings" here.
    property string enabling: ""
    property bool saveFailed: false
    // The enabling save's own body: other attendant saves (a screening
    // choice still on its way) neither finish nor fail it.
    readonly property string enableBody: JSON.stringify({ isEnabled: true })
    function enable(then) { saveFailed = false; enabling = then; settingsBackend.changeSetting("mt", "attendant", enableBody) }
    function enableNow() { enable("confirm") }
    function enableAndComplete() { enable("congrats") }
    function enableAndTest() { enable("test") }
    Connections {
        target: settingsBackend
        function onSettingSaved(name, value) {
            if (name !== "attendant" || value !== root.enableBody || !root.enabling) return
            const then = root.enabling
            root.enabling = ""
            root.markCompleted()
            if (then === "test") callBackend.callPersonalAttendant()
            root.step = then === "confirm" ? "confirm" : "congrats"
        }
        function onSettingFailed(name, value) {
            if (name === "attendant" && value === root.enableBody && root.enabling) { root.enabling = ""; root.saveFailed = true }
        }
    }

    // Teams' languages (ECS personalAttendantSupportedLanguages).
    readonly property var languageNames: ({
        "ar-SA": qsTr("Arabic (Saudi Arabia)"), "zh-CN": qsTr("Chinese (China)"), "zh-TW": qsTr("Chinese (Taiwan)"), "cs-CZ": qsTr("Czech (Czechia)"),
        "da-DK": qsTr("Danish (Denmark)"), "nl-NL": qsTr("Dutch (Netherlands)"), "en-AU": qsTr("English (Australia)"), "en-GB": qsTr("English (United Kingdom)"),
        "en-US": qsTr("English (United States)"), "fi-FI": qsTr("Finnish (Finland)"), "fr-CA": qsTr("French (Canada)"), "fr-FR": qsTr("French (France)"),
        "de-DE": qsTr("German (Germany)"), "el-GR": qsTr("Greek (Greece)"), "hi-IN": qsTr("Hindi (India)"), "id-ID": qsTr("Indonesian (Indonesia)"),
        "it-IT": qsTr("Italian (Italy)"), "ja-JP": qsTr("Japanese (Japan)"), "ko-KR": qsTr("Korean (South Korea)"), "nb-NO": qsTr("Norwegian, Bokmål (Norway)"),
        "pl-PL": qsTr("Polish (Poland)"), "pt-BR": qsTr("Portuguese (Brazil)"), "ru-RU": qsTr("Russian (Russia)"), "es-ES": qsTr("Spanish (Spain)"),
        "es-US": qsTr("Spanish (United States)"), "sv-SE": qsTr("Swedish (Sweden)"), "th-TH": qsTr("Thai (Thailand)"), "tr-TR": qsTr("Turkish (Türkiye)"),
        "en": qsTr("English (United States)"), "fr": qsTr("French (France)")
    })
    readonly property var languages: {
        let codes = []
        try { codes = JSON.parse(backend.ecsSetting("calling", "personalAttendantSupportedLanguages") || "[]") } catch (e) {}
        if (!Array.isArray(codes) || !codes.length) codes = ["ar-SA", "zh-CN", "zh-TW", "cs-CZ", "da-DK", "nl-NL", "en-AU", "en-GB", "en-US", "fi-FI", "fr-CA", "fr-FR", "de-DE", "el-GR", "hi-IN", "id-ID", "it-IT", "ja-JP", "ko-KR", "nb-NO", "pl-PL", "pt-BR", "ru-RU", "es-ES", "es-US", "sv-SE", "th-TH", "tr-TR"]
        return codes.filter(c => !!languageNames[c]).map(c => ({ code: c, name: languageNames[c] }))
    }
    readonly property string languageCode: s.defaultLanguage === "en" ? "en-US" : s.defaultLanguage === "fr" ? "fr-FR" : (s.defaultLanguage || "en-US")

    // VIPs: your priority contacts (Teams' priorityContacts), with the
    // exemption step's additions and removals kept on the step (they stop
    // mattering once the list has them).
    property var vips: []
    property var added: []
    property var removed: []
    readonly property var names: backend.peopleNamesJson ? JSON.parse(backend.peopleNamesJson) : ({})
    // The names of people picked here (from the search result), for the
    // rows of additions not saved yet.
    property var pickedNames: ({})
    function nameOf(m) { return names[m] || pickedNames[m] || "" }
    readonly property var shownVips: vips.filter(m => removed.indexOf(m) < 0).concat(added.filter(m => vips.indexOf(m) < 0 && removed.indexOf(m) < 0))
    function loadVips() { chatBackend.channelAction("people-list", "", "", JSON.stringify({ list: "priority" })) }
    // Teams' Exemptions Continue: the error hides, the button says "Saving
    // your settings" while every addition and removal is saved, and only
    // when all of them succeeded does Review settings come; otherwise "We
    // couldn't save your settings" shows and you stay (Continue again
    // saves what's still missing).
    property var vipSaves: []   // ["people-list-add|<mri>", ...] on their way
    property bool vipFailed: false
    readonly property bool savingVips: vipSaves.length > 0
    function saveVips() {
        if (savingVips) return
        saveFailed = false
        const ops = added.filter(m => vips.indexOf(m) < 0).map(m => ["people-list-add", m])
            .concat(removed.filter(m => vips.indexOf(m) >= 0).map(m => ["people-list-remove", m]))
        if (!ops.length) { go("review"); return }
        vipFailed = false
        vipSaves = ops.map(o => o[0] + "|" + o[1])
        if (!dryForTest) ops.forEach(o => chatBackend.channelAction(o[0], "", "", JSON.stringify({ list: "priority", mri: o[1] })))
    }
    function vipSaved(r) {
        if (r.ok) loadVips()
        const key = r.op + "|" + r.mri
        if (vipSaves.indexOf(key) < 0) return
        if (!r.ok) vipFailed = true
        vipSaves = vipSaves.filter(k => k !== key)
        if (vipSaves.length || step !== "exceptions") return
        if (vipFailed) saveFailed = true
        else go("review")
    }
    Connections {
        target: chatBackend
        function onChannelActionResultChanged() {
            const r = JSON.parse(chatBackend.channelActionResult || "{}")
            if (r.op === "people-list" && r.ok && r.data && r.data.list === "priority") {
                root.vips = r.data.mris || []
                const want = root.vips.filter(m => !root.names[m])
                if (want.length) backend.resolveNames(JSON.stringify(want))
            } else if ((r.op === "people-list-add" || r.op === "people-list-remove") && r.list === "priority") root.vipSaved(r)
        }
    }
    onVisibleChanged: if (visible) { reset(); loadVips() }
    Component.onCompleted: loadVips()

    function stepForTest(st) { go(st) }
    // The harness's VIP save without the network: Continue sends nothing
    // and the results are handed in (the account's list stays as it is).
    property bool dryForTest: false
    function addVipForTest(m, name) { if (name) { const pn = Object.assign({}, pickedNames); pn[m] = name; pickedNames = pn } removed = removed.filter(x => x !== m); if (added.indexOf(m) < 0) added = added.concat([m]) }
    function continueVipsForTest() { saveVips() }
    function vipResultForTest(m, ok) { vipSaved({ op: "people-list-add", list: "priority", mri: m, ok: ok }) }
    readonly property var vipStateForTest: ({ step: step, saving: savingVips, failed: saveFailed, shown: shownVips.map(m => [m, nameOf(m)]), added: added })
    readonly property string stepNow: step

    // Teams' pane background: a lilac wash from the top right.
    Rectangle {
        anchors.fill: parent
        color: root.th.surface
        Rectangle {
            visible: !root.th.dark && !root.th.highContrast
            y: 52; width: parent.width; height: parent.height - 52
            gradient: Gradient {
                orientation: Gradient.Horizontal
                GradientStop { position: 0; color: "#FCFBFE" }
                GradientStop { position: 1; color: "#FBE6F4" }
            }
            Rectangle {
                anchors.fill: parent
                gradient: Gradient {
                    GradientStop { position: 0; color: "#00FFFFFF" }
                    GradientStop { position: 0.55; color: "#FFFFFFFF" }
                }
            }
        }
    }
    // Header: the title (14/600, 20 in) and Close.
    Item {
        id: head
        width: parent.width; height: 52
        Text {
            x: 20; anchors.verticalCenter: parent.verticalCenter
            text: qsTr("Intelligent call delegation")
            font.family: root.th.font; font.pixelSize: 14; font.weight: Font.DemiBold; color: root.th.text
            Accessible.role: Accessible.Heading; Accessible.name: text
        }
        Rectangle {
            id: hcClose
            x: parent.width - 48; anchors.verticalCenter: parent.verticalCenter
            width: 32; height: 32; radius: root.th.radius
            color: clh.hovered ? root.th.rowHover : "transparent"
            FluentIcon { anchors.centerIn: parent; name: "dismiss-20"; size: 20; color: root.th.onFill(hcClose, root.th.textStrong) }
            HoverHandler { id: clh; cursorShape: Qt.PointingHandCursor }
            TapHandler { onTapped: root.closed() }
            Accessible.role: Accessible.Button; Accessible.name: qsTr("Close")
        }
        Rectangle { anchors.bottom: parent.bottom; width: parent.width; height: 1; color: root.th.dividerSoft }
    }

    component PaButton: Rectangle {
        id: pb
        property string label
        property bool primary: false
        signal clicked()
        width: parent ? parent.width : 300; height: 32; radius: root.th.radius
        color: primary ? (pbh.hovered ? root.th.brandHover : root.th.brandFill) : (pbh.hovered ? root.th.rowHover : root.th.surface)
        border.color: primary ? "transparent" : root.th.stroke
        Text { anchors.centerIn: parent; textFormat: Text.PlainText; text: pb.label; font.family: root.th.font; font.pixelSize: 14; font.weight: Font.DemiBold; color: root.th.onFill(pb, pb.primary ? "white" : root.th.text) }
        opacity: enabled ? 1 : 0.6
        HoverHandler { id: pbh; cursorShape: pb.enabled ? Qt.PointingHandCursor : Qt.ArrowCursor }
        TapHandler { enabled: pb.enabled; onTapped: pb.clicked() }
        Accessible.role: Accessible.Button; Accessible.name: label
    }
    component Back: Rectangle {
        id: bk
        signal clicked()
        width: backRow.implicitWidth + 16; height: 32; radius: root.th.radius
        color: bkh.hovered ? root.th.rowHover : "transparent"
        Row { id: backRow; x: 8; anchors.verticalCenter: parent.verticalCenter; spacing: 6
            FluentIcon { anchors.verticalCenter: parent.verticalCenter; name: "arrow-left-20"; size: 20; color: root.th.onFill(bk, root.th.textStrong) }
            Text { anchors.verticalCenter: parent.verticalCenter; text: qsTr("Back"); font.family: root.th.font; font.pixelSize: 14; color: root.th.onFill(bk, root.th.text) }
        }
        HoverHandler { id: bkh; cursorShape: Qt.PointingHandCursor }
        TapHandler { onTapped: bk.clicked() }
        Accessible.role: Accessible.Button; Accessible.name: qsTr("Back")
    }
    // Teams' breadcrumb: Voice › Exemptions › Review settings; steps you've
    // reached are links.
    component Crumbs: Row {
        spacing: 4
        Repeater {
            model: [qsTr("Voice"), qsTr("Exemptions"), qsTr("Review settings")]
            Row {
                id: stepRow
                required property string modelData
                required property int index
                spacing: 4
                FluentIcon { visible: stepRow.index > 0; anchors.verticalCenter: parent.verticalCenter; name: "chevron-right-12"; size: 12; color: root.th.textSecondary }
                Text {
                    readonly property bool current: root.steps[stepRow.index] === root.step
                    readonly property bool link: !current && stepRow.index <= root.reached
                    textFormat: Text.PlainText
                    text: stepRow.modelData
                    font.family: root.th.font; font.pixelSize: 12; font.weight: current ? Font.DemiBold : Font.Normal
                    color: current ? root.th.text : link ? root.th.brand : root.th.disabled
                    TapHandler { enabled: parent.link; onTapped: root.go(root.steps[stepRow.index]) }
                    HoverHandler { cursorShape: parent.link ? Qt.PointingHandCursor : Qt.ArrowCursor }
                    Accessible.role: Accessible.Link; Accessible.name: text
                }
            }
        }
    }
    component ScreenChoice: Column {
        id: screenChoice
        property string label
        property string kind
        spacing: 6
        width: parent ? parent.width : 300
        Text { textFormat: Text.PlainText; text: screenChoice.label; width: parent.width; wrapMode: Text.Wrap; font.family: root.th.font; font.pixelSize: 14; color: root.th.text }
        OutlineDropdown {
            width: parent.width; height: 32
            readonly property var values: ["automatic", "manual"]
            options: [{ label: qsTr("Automatically answer calls") }, { label: qsTr("Let calls ring me first") }]
            current: values.indexOf(screenChoice.kind === "external" ? root.external : root.internal)
            accessibleName: screenChoice.label
            onPicked: i => root.screening(screenChoice.kind, values[i])
        }
    }

    // Teams' save error (pa_onboarding_save_error) under the header.
    Rectangle {
        id: saveError
        visible: root.saveFailed
        anchors.top: head.bottom
        width: parent.width; height: visible ? 40 : 0
        color: root.th.pick("#FDF3F4", "#3F1011", "#000000")
        FluentIcon { x: 20; anchors.verticalCenter: parent.verticalCenter; name: "error-circle-20-filled"; size: 20; color: root.th.pick("#BC2F32", "#DC626D", "#FFFFFF") }
        Text { x: 48; width: parent.width - 60; anchors.verticalCenter: parent.verticalCenter; wrapMode: Text.Wrap; text: qsTr("We couldn't save your settings. Please try again."); font.family: root.th.font; font.pixelSize: 14; color: root.th.text }
        Accessible.role: Accessible.AlertMessage
        Accessible.name: qsTr("We couldn't save your settings. Please try again.")
    }
    Flickable {
        id: flick
        anchors { top: saveError.bottom; bottom: parent.bottom; left: parent.left; right: parent.right }
        contentHeight: body.height + 24
        clip: true
        boundsBehavior: Flickable.StopAtBounds
        ScrollBar.vertical: ScrollBar { policy: ScrollBar.AsNeeded }
        Item {
            id: body
            width: flick.width
            height: { let h = 0; for (const c of children) if (c.visible) h = Math.max(h, c.y + c.height); return h }

            // ---- Splash ----
            Column {
                visible: root.step === "splash"
                x: 20; width: parent.width - 40
                Item { width: 1; height: 17 }
                Image { x: 12; width: 48; height: 48; source: "../assets/illustrations/personal-attendant-avatar.svg"; sourceSize: Qt.size(96, 96) }
                Item { width: 1; height: 49 }
                Text {
                    x: 12; width: parent.width - 24; wrapMode: Text.Wrap
                    text: qsTr("Set up intelligent call delegation")
                    font.family: root.th.font; font.pixelSize: 24; font.weight: Font.DemiBold; lineHeight: 32; lineHeightMode: Text.FixedHeight
                    color: root.th.text
                    Accessible.role: Accessible.Heading; Accessible.name: text
                }
                Item { width: 1; height: 22 }
                Repeater {
                    model: [["person-question-mark-20", qsTr("Know who's calling and why before you answer")], ["flag-20", qsTr("Filter spam calls before they reach you")],
                            ["calendar-ltr-20", qsTr("Handle calls and schedule follow-ups automatically")], ["sparkle-20", qsTr("Stay informed with a summary of every call")]]
                    Rectangle {
                        id: skillTile
                        required property var modelData
                        width: parent.width; height: 65
                        color: root.th.dark ? "#14FFFFFF" : "#B3FFFFFF"
                        Rectangle { anchors.bottom: parent.bottom; width: parent.width; height: 1; color: root.th.dividerSoft }
                        Rectangle {
                            x: 12; anchors.verticalCenter: parent.verticalCenter
                            width: 36; height: 36; radius: 18
                            color: root.th.pick("#E8EBFA", "#2F2F4A", "#000000")
                            FluentIcon { anchors.centerIn: parent; name: skillTile.modelData[0]; size: 20; color: root.th.brand }
                        }
                        Text {
                            x: 60; width: parent.width - 72; anchors.verticalCenter: parent.verticalCenter
                            textFormat: Text.PlainText
                            text: parent.modelData[1]; wrapMode: Text.Wrap
                            font.family: root.th.font; font.pixelSize: 14; lineHeight: 20; lineHeightMode: Text.FixedHeight; color: root.th.text
                        }
                    }
                }
                Item { width: 1; height: 1 }
                PaButton { primary: true; label: qsTr("Get started"); onClicked: root.go("voice") }
                Item { width: 1; height: 8 }
                PaButton { label: qsTr("Enable now"); enabled: !root.enabling; onClicked: root.enableNow() }
            }

            // ---- Voice ----
            Column {
                visible: root.step === "voice"
                x: 20; y: 12; width: parent.width - 40
                spacing: 12
                Back { onClicked: root.reset() }
                Crumbs {}
                Text { width: parent.width; wrapMode: Text.Wrap; text: qsTr("What language should I speak?"); font.family: root.th.font; font.pixelSize: 20; font.weight: Font.DemiBold; color: root.th.text; Accessible.role: Accessible.Heading; Accessible.name: text }
                OutlineDropdown {
                    width: parent.width; height: 32
                    placeholder: qsTr("Select a language")
                    options: root.languages.map(l => ({ label: l.name }))
                    current: root.languages.findIndex(l => l.code === root.languageCode)
                    accessibleName: qsTr("What language should I speak?")
                    onPicked: i => { if (root.languages[i].code !== root.languageCode) root.set({ defaultLanguage: root.languages[i].code }) }
                }
                Item { width: 1; height: 8 }
                PaButton { primary: true; label: qsTr("Continue"); onClicked: root.go("exceptions") }
            }

            // ---- Exemptions (VIPs) ----
            Column {
                visible: root.step === "exceptions"
                x: 20; y: 12; width: parent.width - 40
                spacing: 12
                Back { onClicked: root.go("voice") }
                Crumbs {}
                Text { width: parent.width; wrapMode: Text.Wrap; text: qsTr("Set up VIPs to bypass intelligent call delegation"); font.family: root.th.font; font.pixelSize: 20; font.weight: Font.DemiBold; color: root.th.text; Accessible.role: Accessible.Heading; Accessible.name: text }
                Text { width: parent.width; wrapMode: Text.Wrap; text: qsTr("Any call you don't answer will be handled by intelligent call delegation."); font.family: root.th.font; font.pixelSize: 14; color: root.th.textSecondary }
                Rectangle {
                    id: vipBox
                    width: parent.width; height: 32; radius: root.th.radius
                    color: root.th.input; border.color: vipField.activeFocus ? root.th.brand : root.th.stroke
                    TextInput {
                        id: vipField
                        // (The list can't change while Continue saves it.)
                        enabled: !root.savingVips
                        x: 10; width: parent.width - 20; anchors.verticalCenter: parent.verticalCenter
                        font.family: root.th.font; font.pixelSize: 14; color: root.th.text; clip: true
                        onTextEdited: if (text.trim().length > 1) vipDelay.restart()
                        Text { visible: !vipField.text; text: qsTr("Add people"); color: root.th.textTertiary; font: vipField.font }
                        Accessible.name: qsTr("Add people")
                    }
                    Timer { id: vipDelay; interval: 300; onTriggered: chatBackend.searchPeople(vipField.text.trim()) }
                }
                Column {
                    visible: vipField.text.trim().length > 1
                    width: parent.width
                    Repeater {
                        model: { const p = chatBackend.peopleJson ? JSON.parse(chatBackend.peopleJson) : []; return p.slice(0, 5) }
                        Rectangle {
                            id: hcVipHit
                            required property var modelData
                            width: parent.width; height: 40; radius: root.th.radius
                            color: vhh.hovered ? root.th.rowHover : "transparent"
                            Avatar { x: 6; anchors.verticalCenter: parent.verticalCenter; size: 28; name: parent.modelData.name; photoId: parent.modelData.id }
                            Text { x: 44; anchors.verticalCenter: parent.verticalCenter; textFormat: Text.PlainText; text: parent.modelData.name; font.family: root.th.font; font.pixelSize: 14; color: root.th.onFill(hcVipHit, root.th.text) }
                            HoverHandler { id: vhh; cursorShape: Qt.PointingHandCursor }
                            TapHandler {
                                enabled: !root.savingVips
                                onTapped: {
                                    const m = Mri.work(parent.modelData.id)
                                    const pn = Object.assign({}, root.pickedNames); pn[m] = parent.modelData.name || ""; root.pickedNames = pn
                                    root.removed = root.removed.filter(x => x !== m)
                                    if (root.added.indexOf(m) < 0) root.added = root.added.concat([m])
                                    vipField.text = ""
                                }
                            }
                        }
                    }
                }
                Text { visible: root.shownVips.length > 0; textFormat: Text.PlainText; text: qsTr("VIPs") + " (" + root.shownVips.length + ")"; font.family: root.th.font; font.pixelSize: 14; font.weight: Font.DemiBold; color: root.th.text }
                Repeater {
                    model: root.shownVips
                    Item {
                        id: vipRow
                        required property string modelData
                        width: parent.width; height: 40
                        Avatar { anchors.verticalCenter: parent.verticalCenter; size: 28; name: root.nameOf(parent.modelData); photoId: parent.modelData }
                        Text { x: 40; width: parent.width - 80; elide: Text.ElideRight; anchors.verticalCenter: parent.verticalCenter; textFormat: Text.PlainText; text: root.nameOf(parent.modelData); font.family: root.th.font; font.pixelSize: 14; color: root.th.text }
                        Rectangle {
                            id: hcRemove
                            anchors.right: parent.right; anchors.verticalCenter: parent.verticalCenter
                            width: 32; height: 32; radius: root.th.radius
                            color: rmh.hovered ? root.th.rowHover : "transparent"
                            FluentIcon { anchors.centerIn: parent; name: "dismiss-20"; size: 16; color: root.th.onFill(hcRemove, root.th.textStrong) }
                            HoverHandler { id: rmh; cursorShape: Qt.PointingHandCursor }
                            TapHandler { enabled: !root.savingVips; onTapped: { const m = vipRow.modelData; root.added = root.added.filter(x => x !== m); if (root.removed.indexOf(m) < 0) root.removed = root.removed.concat([m]) } }
                            Accessible.role: Accessible.Button; Accessible.name: qsTr("Remove %1 from exemptions").arg(root.nameOf(parent.modelData))
                        }
                    }
                }
                Item { width: 1; height: 8 }
                PaButton { primary: true; label: root.savingVips ? qsTr("Saving your settings") : qsTr("Continue"); enabled: !root.savingVips; onClicked: root.saveVips() }
            }

            // ---- Review settings ----
            Column {
                visible: root.step === "review"
                x: 20; y: 12; width: parent.width - 40
                spacing: 12
                Back { onClicked: root.go("exceptions") }
                Crumbs {}
                Text { width: parent.width; wrapMode: Text.Wrap; text: qsTr("Review other settings"); font.family: root.th.font; font.pixelSize: 20; font.weight: Font.DemiBold; color: root.th.text; Accessible.role: Accessible.Heading; Accessible.name: text }
                Text { width: parent.width; wrapMode: Text.Wrap; text: qsTr("You can always change these later in Teams settings."); font.family: root.th.font; font.pixelSize: 14; color: root.th.textSecondary }
                ScreenChoice { visible: root.extChoice; kind: "external"; label: qsTr("Choose how external calls are handled") }
                ScreenChoice { visible: root.intChoice; kind: "internal"; label: qsTr("Choose how internal calls are handled") }
                Item {
                    visible: root.followUps
                    width: parent.width; height: 32
                    Text { anchors.verticalCenter: parent.verticalCenter; text: qsTr("Follow-ups"); font.family: root.th.font; font.pixelSize: 14; color: root.th.text }
                    SettingsParts.Button { anchors.right: parent.right; anchors.verticalCenter: parent.verticalCenter; label: qsTr("Manage"); onClicked: root.openSettings("personal_attendant_booking_manage_hours") }
                }
                Item {
                    width: parent.width; height: 32
                    Text { anchors.verticalCenter: parent.verticalCenter; width: parent.width - 60; wrapMode: Text.Wrap; text: qsTr("Display banner for answered calls"); font.family: root.th.font; font.pixelSize: 14; color: root.th.text }
                    SettingsParts.Toggle { anchors.right: parent.right; anchors.verticalCenter: parent.verticalCenter; stateLabel: false; on: root.banner; accessibleName: qsTr("Display banner for answered calls"); onToggled: v => root.set({ enableScreeningNotification: v }) }
                }
                Item { width: 1; height: 8 }
                PaButton { primary: true; label: root.enabling === "test" ? qsTr("Saving your settings") : qsTr("Enable and make a test call"); enabled: !root.enabling; onClicked: root.enableAndTest() }
                PaButton { label: root.enabling === "congrats" ? qsTr("Saving your settings") : qsTr("Enable and complete setup"); enabled: !root.enabling; onClicked: root.enableAndComplete() }
            }

            // ---- Done: after Enable now (what's configured) or finishing ----
            Column {
                visible: root.step === "confirm" || root.step === "congrats"
                x: 20; y: 24; width: parent.width - 40
                spacing: 12
                Image { width: 48; height: 48; source: "../assets/illustrations/personal-attendant-avatar.svg"; sourceSize: Qt.size(96, 96) }
                Text { width: parent.width; wrapMode: Text.Wrap; text: qsTr("Intelligent call delegation is ready to answer your calls."); font.family: root.th.font; font.pixelSize: 20; font.weight: Font.DemiBold; color: root.th.text; Accessible.role: Accessible.Heading; Accessible.name: text }
                Text { visible: root.step === "confirm"; width: parent.width; text: qsTr("Here is what's configured for you:"); font.family: root.th.font; font.pixelSize: 14; color: root.th.text }
                Repeater {
                    model: root.step === "confirm" ? [
                        ["local-language-20", qsTr("%1 is your default language").arg((root.languageNames[root.languageCode] || "").replace(/ \(.*\)$/, ""))],
                        ["call-20", qsTr("External and internal calls are set to be answered on your behalf.")],
                        ["star-20", qsTr("Calls from your VIPs go directly to you")],
                        ["flag-20", qsTr("Spam call filtering is enabled")]] : []
                    Row {
                        required property var modelData
                        spacing: 12
                        FluentIcon { name: parent.modelData[0]; size: 20; color: root.th.brand }
                        Text { width: 260; wrapMode: Text.Wrap; textFormat: Text.PlainText; text: parent.modelData[1]; font.family: root.th.font; font.pixelSize: 14; color: root.th.text }
                    }
                }
                Item { width: 1; height: 8 }
                PaButton { primary: true; label: qsTr("Finish"); onClicked: root.step = "summary" }
                PaButton { visible: root.step === "confirm"; label: qsTr("Go to settings"); onClicked: root.openSettings("personal_attendant_group_section_title") }
            }

            // ---- Summary (set up) ----
            Column {
                visible: root.step === "summary"
                x: 20; y: 16; width: parent.width - 40
                spacing: 16
                Rectangle {
                    width: parent.width; height: 64; radius: 8
                    color: root.th.pick("#FFFFFF", "#292929", "#000000"); border.color: root.th.stroke
                    Image { x: 12; anchors.verticalCenter: parent.verticalCenter; width: 32; height: 32; source: "../assets/illustrations/personal-attendant-avatar.svg"; sourceSize: Qt.size(64, 64) }
                    Text { x: 56; anchors.verticalCenter: parent.verticalCenter; width: parent.width - 120; wrapMode: Text.Wrap; text: root.on ? qsTr("Intelligent call delegation is active") : qsTr("Intelligent call delegation"); font.family: root.th.font; font.pixelSize: 14; font.weight: Font.DemiBold; color: root.th.text }
                    SettingsParts.Toggle { visible: root.userChoice; anchors.right: parent.right; anchors.rightMargin: 12; anchors.verticalCenter: parent.verticalCenter; stateLabel: false; on: root.on; accessibleName: qsTr("Toggle Call Delegation on or off"); onToggled: v => root.set({ isEnabled: v }) }
                }
                ScreenChoice { visible: root.extChoice; kind: "external"; label: qsTr("Choose how external calls are handled") }
                ScreenChoice { visible: root.intChoice; kind: "internal"; label: qsTr("Choose how internal calls are handled") }
                Item {
                    width: parent.width; height: 32
                    Text { anchors.verticalCenter: parent.verticalCenter; width: parent.width - 110; elide: Text.ElideRight; textFormat: Text.PlainText; text: root.vips.length ? qsTr("VIPs") + " (" + root.vips.length + ")" : qsTr("VIPs"); font.family: root.th.font; font.pixelSize: 14; color: root.th.text }
                    SettingsParts.Button { anchors.right: parent.right; anchors.verticalCenter: parent.verticalCenter; label: qsTr("Manage priority access"); onClicked: root.openSettings("privacy_manage_priority_access") }
                }
                Item {
                    width: parent.width; height: 32
                    Text { anchors.verticalCenter: parent.verticalCenter; width: parent.width - 60; wrapMode: Text.Wrap; text: qsTr("Display banner for answered calls"); font.family: root.th.font; font.pixelSize: 14; color: root.th.text }
                    SettingsParts.Toggle { anchors.right: parent.right; anchors.verticalCenter: parent.verticalCenter; stateLabel: false; on: root.banner; accessibleName: qsTr("Display banner for answered calls"); onToggled: v => root.set({ enableScreeningNotification: v }) }
                }
                Text {
                    text: qsTr("More settings")
                    font.family: root.th.font; font.pixelSize: 14; color: root.th.brand
                    TapHandler { onTapped: root.openSettings("personal_attendant_group_section_title") }
                    HoverHandler { cursorShape: Qt.PointingHandCursor }
                    Accessible.role: Accessible.Link; Accessible.name: qsTr("Open more Call Delegation settings")
                }
            }
        }
    }
}
