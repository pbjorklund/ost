pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Window

// Profile picture, or initials in Teams' muted per-person colour when
// there is none.
Rectangle {
    id: root
    property string name
    property int size: 32
    /// Whose picture: "me", a user MRI/object id, or "team:<group id>".
    /// Empty shows initials only.
    property string photoId: ""
    /// Teams draw teams as rounded squares, people as circles.
    property bool square: false
    /// A square's corner: 4 in lists, 2 in headers (as measured).
    property real squareRadius: theme.radius
    /// A group chat without a picture: Teams' grey circle with people.
    property bool group: false
    /// A meeting's chat: Teams' #C5CBFA circle with the 16 px calendar
    /// glyph in brand (measured on winpc at 20 and 32 px).
    property bool meeting: false
    /// The meeting glyph: an event's or meeting's group chat (Teams'
    /// backroom-chat-icon) has the calendar with a lock.
    property string meetingIcon: "meeting-chat-20"
    /// The glyph's size: 16 in lists and cards, 32 (filling it) in the
    /// chat header.
    property int meetingGlyph: 16
    /// A phone number (a 4: person): Teams' picture for one, the Person 20
    /// glyph in white on mediumturquoise (#48D1CC), the glyph 20/32 of the
    /// avatar (its data: SVG has viewBox -6 -6 32 32), the same for every
    /// number and theme (read in Teams 26304's Calls app, 2026-11-29).
    property bool phone: false
    /// Teams take initials from the first two words of a team's name.
    property string initialsText: ""
    // Ask only once the name is known: Teams draws the initials picture
    // from it for people without a photo.
    readonly property bool canAsk: !phone && photoId.length > 0 && name.length > 0 && name !== "?"
    property string photo: canAsk ? backend.photoFor(photoId, name) : ""
    onCanAskChanged: photo = canAsk ? backend.photoFor(photoId, name) : ""
    onPhotoIdChanged: photo = canAsk ? backend.photoFor(photoId, name) : ""
    onNameChanged: photo = canAsk ? backend.photoFor(photoId, name) : ""
    Connections {
        target: backend
        enabled: root.canAsk && root.photo.length === 0 && !root.isSelf
        function onPhotoReady(id) { if (id === root.photoId) root.photo = backend.photoFor(root.photoId, root.name) }
    }
    // Your own picture changes from OST (a personal account's Change
    // profile picture): its file keeps its name, so each new one is asked
    // for under a fresh URL (the image cache would show the old one).
    readonly property bool isSelf: photoId.length > 0 && (photoId === backend.userMri || photoId === "me")
    Connections {
        target: backend
        enabled: root.canAsk && root.isSelf
        function onPhotoReady(id) {
            if (id !== root.photoId) return
            const u = backend.photoFor(root.photoId, root.name)
            root.photo = u ? u + "#" + Date.now() : ""
        }
    }
    // A group chat's picture changes with its members: take the new one
    // when OST forgets the old (members added or removed).
    Connections {
        target: backend
        enabled: root.canAsk && root.photo.length > 0 && root.photoId.indexOf("chat:") === 0
        function onPhotoReady(id) { if (id === root.photoId) root.photo = backend.photoFor(root.photoId, root.name) }
    }
    /// Presence availability (Available, Busy, DoNotDisturb, Away,
    /// BeRightBack, Offline…); empty hides the badge.
    property string presence: ""
    /// Out of office (the badge's open / purple drawing).
    property bool outOfOffice: false
    /// What shows behind a picture (an agent's logo sits on Teams'
    /// NeutralBackground2).
    property color photoBackground: "transparent"
    /// Clicking opens the person's profile card (Teams does this for
    /// people's pictures in messages, the people pane and 1:1 headers).
    property bool opensProfile: false
    // Hovering opens the compact card (HoverCard), clicking the full one.
    HoverHandler {
        enabled: root.opensProfile && root.photoId.indexOf("8:orgid:") === 0; cursorShape: Qt.PointingHandCursor
        onHoveredChanged: if (theme.hoverCard) { if (hovered) theme.hoverCard.hoverEnter(root.photoId, root, root.name, root.presence); else theme.hoverCard.hoverLeave() }
    }
    TapHandler {
        enabled: root.opensProfile && root.photoId.indexOf("8:orgid:") === 0
        onTapped: { if (theme.hoverCard) theme.hoverCard.close(); backend.requestProfile(root.photoId) }
    }
    width: size
    height: size
    radius: square ? squareRadius : size / 2
    /// Fluent's colourful avatar, as Teams' Fluent pickers draw people
    /// without a picture (Meeting options): the colour hashed from the name
    /// with Fluent's getHashCode over its 30 persona colours (Background2
    /// with Foreground2 initials, swapped in dark), the initials in Fluent's
    /// type ramp, one initial at 16 px. Read from Teams on winpc 2026-11-11.
    property bool colorful: false
    readonly property var fluentPalette: [
        ["#D69CA5", "#420610"], ["#EEACB2", "#6E0811"], ["#F1BBBC", "#751D1F"], ["#EFC4AD", "#712D09"], ["#FFDDB3", "#8F4E00"],
        ["#F9E2AE", "#835B00"], ["#ECDFA5", "#6C5700"], ["#E0CEA2", "#553E06"], ["#DDC3B0", "#50301A"], ["#BDD99B", "#294903"],
        ["#A8F0CD", "#00723B"], ["#9AD29A", "#063B06"], ["#A6E9ED", "#00666D"], ["#9BD9DB", "#02494C"], ["#94C8D4", "#00333F"],
        ["#A9D3F2", "#004377"], ["#9ABFDC", "#002C4E"], ["#C8D1FA", "#2C3C85"], ["#A3B2E8", "#001665"], ["#D2CCF8", "#3F3682"],
        ["#C6B1DE", "#341A51"], ["#D9A7E0", "#4C0D55"], ["#E6BFED", "#63276D"], ["#F7C0E3", "#80215D"], ["#ECA5D1", "#6B0043"],
        ["#D696C0", "#43002B"], ["#D7D4D4", "#444241"], ["#CECCCB", "#343231"], ["#CDD6D8", "#3B4447"], ["#BCC3C7", "#202427"]]
    readonly property var fluentColors: {
        let h = 0
        for (let i = name.length - 1; i >= 0; i--) {
            const ch = name.charCodeAt(i), shift = i % 8
            h ^= (ch << shift) + (ch >> (8 - shift))
        }
        const pair = fluentPalette[Math.abs(h) % fluentPalette.length]
        return [theme.pick(pair[0], pair[1]), theme.pick(pair[1], pair[0])]
    }
    readonly property var swatches: ["#E8C8CA", "#D6E6F7", "#DFF6DD", "#FCE4D6", "#E9E3F7", "#D4EDEB"]
    readonly property var inks: ["#751D1F", "#0F548C", "#0E700E", "#8A3707", "#5C2E91", "#00666D"]
    readonly property int hue: {
        let h = 0
        for (let i = 0; i < name.length; i++) h = (h * 31 + name.charCodeAt(i)) % 997
        return h % swatches.length
    }
    // High contrast (Teams, measured on winpc 2026-11-15): a person's or
    // group's picture inside a 2 px white ring, initials white on black, a
    // meeting's glyph white on black in a 0.67 px white ring.
    /// High contrast's white ring (Fluent's avatar); Teams' call stage
    /// draws its large pictures without one.
    property bool ring: true
    readonly property bool hc: theme.highContrast && !square && ring
    readonly property real hcInset: hc && !meeting ? 2 : 0
    color: hc ? "#000000" : meeting ? "#C5CBFA" : phone ? "#48D1CC" : picShown ? photoBackground : group ? "#949494" : colorful ? fluentColors[0] : swatches[hue]
    border.color: hc ? "#FFFFFF" : "transparent"
    border.width: hc ? (meeting ? 0.67 : 2) : 0

    function initials(n) {
        // Fluent's getInitials drops anything in brackets first, so your
        // notes chat "{you} (You)" shows your own initials (Teams free:
        // "OST Personal 2 (You)" is O2), not "O(".
        const words = n.replace(/[([{<][^)\]}>]*[)\]}>]/g, " ").trim().split(/\s+/).filter(w => w.length > 0)
        if (words.length === 0) return "?"
        if (words.length === 1) return words[0].substring(0, 2).toUpperCase()
        return (words[0][0] + words[words.length - 1][0]).toUpperCase()
    }

    // (Made only for an avatar with a picture: TASK-0484.)
    readonly property bool picShown: !!photoLoader.item && photoLoader.item.shown
    Loader {
        id: photoLoader
        anchors.fill: parent
        active: root.photo.length > 0
        sourceComponent: Item {
            readonly property bool shown: pic.shown
            // Use the Canvas image loader so its readiness and paint concern
            // the same decoded pixels, including with the software renderer.
            // Painted at twice the avatar's size and scaled down, so the picture
            // (often Teams' small initials image) stays sharp on scaled screens
            // where a canvas the avatar's size would be stretched and blurred. At a
            // device pixel ratio of 2 or more the canvas is already made at the
            // screen's ratio: no oversampling there (it was 4x the pixels again;
            // TASK-0484).
            Canvas {
                id: pic
                readonly property real oversample: Screen.devicePixelRatio >= 2 ? 1 : 2
                x: root.hcInset; y: root.hcInset
                width: (root.width - 2 * root.hcInset) * oversample; height: (root.height - 2 * root.hcInset) * oversample
                scale: 1 / oversample
                transformOrigin: Item.TopLeft
                smooth: true
                antialiasing: true
                visible: !root.meeting && root.photo.length > 0
                property string requestedPhoto: ""
                property string drawnPhoto: ""
                property string presentedPhoto: ""
                readonly property bool shown: visible && presentedPhoto !== "" && presentedPhoto === root.photo
                function loadPhoto() {
                    if (!available || requestedPhoto === root.photo) return
                    if (requestedPhoto) unloadImage(requestedPhoto)
                    requestedPhoto = root.photo
                    presentedPhoto = ""
                    // Photo fetches go through the backend; Canvas only reads its local file.
                    if (requestedPhoto.startsWith("file:///"))
                        loadImage(requestedPhoto, Qt.size(Math.ceil(width * Screen.devicePixelRatio), Math.ceil(height * Screen.devicePixelRatio)))
                    requestPaint()
                }
                Connections { target: root; function onPhotoChanged() { pic.loadPhoto() } }
                onAvailableChanged: loadPhoto()
                Component.onCompleted: loadPhoto()
                onImageLoaded: requestPaint()
                onVisibleChanged: requestPaint()
                onPainted: presentedPhoto = drawnPhoto
                onPaint: {
                    const ctx = getContext("2d")
                    ctx.reset()
                    drawnPhoto = ""
                    if (!requestedPhoto || !isImageLoaded(requestedPhoto)) return
                    ctx.beginPath()
                    if (root.square) {
                        ctx.roundedRect(0, 0, width, height, root.squareRadius * oversample, root.squareRadius * oversample)
                    } else {
                        ctx.arc(width / 2, height / 2, width / 2, 0, 2 * Math.PI)
                    }
                    ctx.closePath()
                    ctx.clip()
                    ctx.drawImage(requestedPhoto, 0, 0, width, height)
                    drawnPhoto = requestedPhoto
                }
            }
        }
    }

    // The glyphs and the presence badge are made only when shown: an
    // avatar is made per message, row and person, and these hidden parts
    // were most of each (TASK-0484).
    Loader {
        active: root.meeting
        anchors.centerIn: parent
        sourceComponent: FluentIcon {
            name: root.meetingIcon; size: root.meetingGlyph
            color: root.hc ? "#FFFFFF" : "#5B5FC7"
        }
    }
    Loader {
        active: root.group && !root.meeting && !root.picShown
        anchors.centerIn: parent
        sourceComponent: FluentIcon {
            name: root.size > 24 ? "people-team-20" : "people-team-16"
            size: Math.round(root.size * 0.55)
            color: "white"
        }
    }
    Loader {
        active: root.phone && !root.meeting
        anchors.centerIn: parent
        sourceComponent: FluentIcon {
            name: "person-20"
            size: Math.round(root.size * 20 / 32)
            color: "#FFFFFF"
        }
    }
    Text {
        visible: !root.picShown && !root.group && !root.meeting && !root.phone
        anchors.centerIn: parent
        textFormat: Text.PlainText
        text: root.initialsText || (root.colorful && root.size <= 16 ? root.initials(root.name).charAt(0) : root.initials(root.name))
        color: root.hc ? "#FFFFFF" : root.colorful ? root.fluentColors[1] : root.inks[root.hue]
        font.family: theme.font
        font.pixelSize: root.colorful ? (root.size <= 24 ? 10 : root.size <= 28 ? 12 : root.size <= 40 ? 14 : Math.round(root.size * 0.38)) : Math.round(root.size * 0.38)
        font.weight: Font.DemiBold
    }

    // Presence badge, flush with the avatar's bottom-right corner.
    Loader {
        id: badgeLoader
        readonly property int total: root.size >= 96 ? 28 : root.size >= 64 ? 20 : root.size >= 56 ? 16
            : root.size >= 40 ? 12 : root.size >= 28 ? 10 : 6
        active: root.presence.length > 0
        x: root.width - total; y: root.height - total
        sourceComponent: PresenceBadge {
            presence: root.presence
            total: badgeLoader.total
        }
        Binding { target: badgeLoader.item; property: "outOfOffice"; value: root.outOfOffice; when: badgeLoader.item !== null }
    }
}
