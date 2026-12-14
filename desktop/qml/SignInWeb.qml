import QtQuick
import QtWebEngine
import "sign_in_nav.mjs" as SignInNav
import "sign_in_passkeys.mjs" as SignInPasskeys

// Microsoft's sign-in page (SignIn.qml loads it by its address, so Qt
// WebEngine is loaded only once a web page is first shown; TASK-0492).
WebEngineView {
    id: view
    /// The sign-in (SignIn.qml: its page and web profile), the backend and
    /// the main window (for --seti-signin's picture).
    required property var signIn
    required property var backend
    required property var window_
    /// The app's theme (for the WebAuthn dialog).
    required property Theme theme
    // The page's user scripts (Qt WebEngine doesn't describe their
    // collection's type to qmllint).
    // qmllint disable unresolved-type
    readonly property var scripts: view.userScripts
    // qmllint enable unresolved-type
    // OST's shared web profile, once it exists (see WebApp).
    property bool ready: false
    Component.onCompleted: Qt.callLater(() => {
        if (view.signIn.webProfile) profile = view.signIn.webProfile.shared()
        if (Qt.application.arguments.includes("--sign-in-without-passkeys")) {
            var fallback = WebEngine.script()
            fallback.name = "ost-sign-in-without-passkeys"
            fallback.injectionPoint = WebEngineScript.DocumentCreation
            fallback.worldId = WebEngineScript.MainWorld
            fallback.runsOnSubFrames = false
            fallback.sourceCode = SignInPasskeys.withoutPasskeys
            scripts.insert(fallback)
        }
        // Teams desktop's sign-in takes a work or a personal address.
        // Microsoft's work page refuses a personal one ("You can't sign
        // in here with a personal account"): its refusal (the
        // #usernameError box beside the address) is reported, and OST
        // goes on with the personal sign-in when it is a Microsoft
        // account's address.
        var watch = WebEngine.script()
        watch.name = "ost-sign-in-address"
        watch.injectionPoint = WebEngineScript.DocumentReady
        watch.worldId = WebEngineScript.ApplicationWorld
        watch.runsOnSubFrames = false
        watch.sourceCode = "(function () {\n"
            + "  if (location.hostname !== 'login.microsoftonline.com') return;\n"
            + "  var sent = '';\n"
            + "  setInterval(function () {\n"
            + "    var e = document.getElementById('usernameError');\n"
            + "    var u = document.querySelector('input[name=loginfmt]');\n"
            + "    var v = u ? (u.value || '').trim() : '';\n"
            + "    if (e && e.offsetParent !== null && (e.textContent || '').trim() && v && v !== sent) {\n"
            + "      sent = v; console.log('ost-sign-in-address-refused ' + v);\n"
            + "    }\n"
            + "  }, 300);\n"
            + "})();"
        scripts.insert(watch)
        ready = true
    })
    onJavaScriptConsoleMessage: (level, message, line, source) => {
        const tag = "ost-sign-in-address-refused "
        if (!message.startsWith(tag) || !url.toString().startsWith("https://login.microsoftonline.com/")) return
        view.backend.signInAddressRefused(message.slice(tag.length))
    }
    // Nothing loads (no renderer) until there is a page; about:blank once
    // one has been (TASK-0484).
    property bool used: false
    url: ready && view.signIn.page ? view.signIn.page : used ? "about:blank" : ""
    onUrlChanged: if (url.toString() !== "") used = true
    settings.javascriptCanOpenWindows: false
    onNavigationRequested: req => {
        // Only the page itself answers the sign-in: a frame inside it
        // going to the return address is refused and changes nothing
        // (sign_in_nav.mjs).
        if (SignInNav.navigation(req.url.toString(), req.isMainFrame,
                                 u => view.backend.signInReturnAddress(u),
                                 u => view.backend.signInNavigated(u, false)) === "reject")
            req.reject()
    }
    onPermissionRequested: p => p.deny()
    // A passkey on a security key (WebAuthn): Qt asks for a dialog and
    // has none of its own, so OST shows one; its Cancel lets
    // Microsoft's page offer its other ways to sign in (issue #402).
    onWebAuthUxRequested: request => webAuth.show(request)
    // --seti-signin --shots=<dir> (TASK-0078): a new profile's sign-in
    // page, logged and pictured once Microsoft's page has loaded.
    onLoadingChanged: info => {
        if (Qt.application.arguments.indexOf("--seti-signin") < 0 || info.status !== WebEngineView.LoadSucceededStatus || url.toString() === "about:blank") return
        console.warn("SETI signin loaded", url.toString().split("?")[0], JSON.stringify(title))
        signInShot.restart()
    }
    Timer {
        id: signInShot
        interval: 3000
        onTriggered: {
            const dir = (Qt.application.arguments.find(a => a.startsWith("--shots=")) || "--shots=.").slice(8) + "/"
            view.window_.contentItem.grabToImage(r => { r.saveToFile(dir + "si-signin.png"); console.warn("SETI signin shot"); Qt.quit() })
        }
    }

    // Created with the page, so Qt WebEngine still loads only once a web
    // page is first shown (TASK-0492).
    WebAuthDialog {
        id: webAuth
        th: view.theme
    }
}
