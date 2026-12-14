import QtQuick
import QtQuick.Controls.Basic

// Teams' hover bar (message-actions-container, measured in the client): a
// 32 px popover, white with Fluent's shadow16. Inside: 7 px in, the quick
// reactions (32 x 32 buttons, the emoticon 20 px at 6, growing to 1.2x on
// hover; pressed ones underlined), More reactions, a divider (8 px, its 1 px
// line 21 px tall), the contextual actions, More options; 7 px after (Teams
// desktop 26334, 2026-12-13: 246 wide over a message with a quote action,
// every button 32 x 32; TASK-0785). The host is the Conversation.
Item {
    id: bar
    property var host
    property var message: ({})
    readonly property var reactions: message && message.reactions ? message.reactions : []
    // Contextual actions: [{key: "edit"|"reply", icon, tip}].
    property var acts: []
    // (Edit only where Teams offers it: host.canEdit, TASK-0645.)
    readonly property var shownActs: acts.filter(a => a.key !== "edit" || !host.canEdit || host.canEdit(message) || !!(message && message.scheduled_at))
    /// A scheduled message has no reactions (Teams: Edit and More only).
    readonly property bool reactionsShown: !(message && message.scheduled_at) && host.canReact !== false
    /// "thread": Reply in thread (a Threads-layout channel).
    signal threadRequested(var message)
    // Which menu ··· opens: "chat", "post" or "reply" (Teams' ChatMessage,
    // ChannelPost and ChannelReply).
    property string context: "chat"
    // Hovered, or its ··· has the keyboard (its menu's Esc gives it back;
    // Teams keeps the bar up, its tooltip showing, until the focus leaves).
    readonly property bool hovered: barHover.hovered || moreButton.activeFocus
    readonly property alias moreButtonForTest: moreButton
    readonly property var quick: host.quickReactions
    height: 32
    width: 7 + (reactionsShown ? (quick.length + 1) * 32 + 8 : 0) + shownActs.length * 32 + 32 + 7
    // Keyboard focus on the quick reactions (Teams' React to the last
    // message focuses the first, `firstReactionItem-<id>`): Left / Right
    // move, Enter or Space reacts, Escape leaves.
    property int kbIndex: -1
    signal keyboardDone()
    function focusReactions() { if (!reactionsShown || !quick.length) return; kbIndex = 0; bar.forceActiveFocus() }
    onActiveFocusChanged: if (!activeFocus) kbIndex = -1
    function kbReact() {
        const key = quick[kbIndex]
        const mine = reactions.find(r => r.mine && r.my_key === key)
        if (!mine && reactions.filter(r => r.mine).length >= host.reactionLimit) return
        host.react(message.id, mine ? mine.my_key : key, !mine)
    }
    Keys.onLeftPressed: kbIndex = Math.max(0, kbIndex - 1)
    Keys.onRightPressed: kbIndex = Math.min(quick.length - 1, kbIndex + 1)
    Keys.onReturnPressed: kbReact()
    Keys.onEnterPressed: kbReact()
    Keys.onSpacePressed: kbReact()
    // Esc leaves the bar: the host takes the focus (Conversation: the
    // compose box); a host that doesn't (channel posts, threads, Discover)
    // still gets the bar to let go of it, so it hides.
    Keys.onEscapePressed: {
        keyboardDone()
        if (moreButton.activeFocus || bar.activeFocus) { moreButton.focus = false; bar.focus = false }
    }
    FluentSurface { anchors.fill: parent; depth: 16; radius: 4 }
    // The bar overlaps the message above (or the post's card edge): the
    // pointer on the bar hovers only the bar, so that message doesn't
    // take the hover (and its own bar) while you move up to this one's ···.
    HoverHandler { id: barHover; blocking: true }
    Accessible.role: Accessible.ToolBar
    Accessible.name: qsTr("Reactions and message actions")
    Row {
        x: 7
        Repeater {
            model: bar.reactionsShown ? bar.quick : []
            Item {
                id: quickBtn
                required property string modelData
                required property int index
                // Fluent's keyboard focus outline (colorStrokeFocus2, 2 px).
                Rectangle {
                    visible: bar.activeFocus && bar.kbIndex === quickBtn.index
                    anchors.fill: parent; radius: 4; color: "transparent"
                    border.width: 2; border.color: theme.pick("#000000", "#FFFFFF", "#FFFFFF")
                }
                // Pressed when we reacted with exactly this id
                // (Teams: aria-pressed, a 14 x 2 underline).
                readonly property var mineAlready: bar.reactions.find(r => r.mine && r.my_key === modelData)
                width: 32; height: 32
                Emoticon {
                    anchors.centerIn: parent
                    key: quickBtn.modelData; named: "medium"; size: 20
                    scale: quickHover.hovered ? 1.2 : 1
                    Behavior on scale { NumberAnimation { duration: 100 } }
                }
                PressedLine { visible: !!quickBtn.mineAlready }
                HoverHandler { id: quickHover; cursorShape: Qt.PointingHandCursor }
                // At the limit only removing is allowed, and the
                // tooltip says why (Teams 348213).
                readonly property bool refused: !mineAlready && bar.reactions.filter(r => r.mine).length >= host.reactionLimit
                TapHandler { onTapped: if (!quickBtn.refused) host.react(bar.message.id, quickBtn.mineAlready ? quickBtn.mineAlready.my_key : quickBtn.modelData, !quickBtn.mineAlready) }
                ToolTip {
                    visible: quickHover.hovered; delay: 500
                    y: -height - 4; padding: 8
                    background: FluentSurface { depth: 16; radius: 4 }
                    contentItem: Text { textFormat: Text.PlainText; text: quickBtn.refused ? host.limitText : backend.emoticonName(quickBtn.modelData); font.family: theme.font; font.pixelSize: theme.small; color: theme.text }
                }
                Accessible.role: Accessible.Button
                Accessible.name: backend.emoticonName(modelData)
                Accessible.checked: !!mineAlready
            }
        }
        BarButton {
            visible: bar.reactionsShown
            icon: "emoji-add-20"; tip: qsTr("More reactions")
            // Pressed when we reacted with something not offered
            // above.
            pressed: bar.reactions.some(r => r.mine && host.quickReactions.indexOf(r.my_key) < 0)
            onClicked: host.openReactionPicker(bar.message.id, bar)
        }
        Item {
            visible: bar.reactionsShown
            width: 8; height: 32
            Rectangle { x: 4; y: 5; width: 1; height: 21; color: theme.divider }
        }
        Repeater {
            model: bar.shownActs
            BarButton {
                required property var modelData
                icon: modelData.icon; tip: modelData.tip
                onClicked: modelData.key === "edit" ? host.startEdit(bar.message) : modelData.key === "thread" ? bar.threadRequested(bar.message) : host.replyWithQuote(bar.message)
            }
        }
        // Focused after its menu's Esc: a second Esc leaves the bar (the
        // bar's Keys: Teams goes to the message; here the compose box).
        BarButton { id: moreButton; icon: "more-horizontal-20"; tip: qsTr("More options"); height: 32; onClicked: host.openMessageMenu(bar.message, moreButton, false, 0, moreButton.height, bar.context) }
    }
}
