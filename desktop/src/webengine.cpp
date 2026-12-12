// Qt WebEngine needs Qt Quick on a graphics API it can share textures with,
// chosen before the QGuiApplication exists. OST doesn't link Qt WebEngine:
// QML loads it (its QtWebEngine import) the first time a web page is shown
// (TASK-0492), so this one call is plain Qt Quick.
#include <QtCore/QCoreApplication>
#include <QtCore/QPointer>
#include <QtCore/QTimer>
#include <QtGui/QKeyEvent>
#include <QtGui/QMouseEvent>
#include <QtQuick/QQuickItem>
#include <QtQuick/QQuickWindow>

extern "C" void ost_webengine_initialize() noexcept
{
    // What QtWebEngineQuick::initialize() does (Qt 6.10; its
    // QtWebEngineCore::initialize() is empty): OpenGL, unless an API Qt
    // WebEngine also supports was chosen.
    const auto api = QQuickWindow::graphicsApi();
    if (api != QSGRendererInterface::OpenGL && api != QSGRendererInterface::Vulkan && api != QSGRendererInterface::Metal
        && api != QSGRendererInterface::Direct3D11)
        QQuickWindow::setGraphicsApi(QSGRendererInterface::OpenGL);
}

#include <QtCore/QLibraryInfo>
#include <atomic>
#include <dlfcn.h>

// Qt WebEngine's libraries opened ahead of the silent renewal, on whatever
// thread calls this (the backend calls it off the UI thread): opening them
// reads their pages and applies their relocations, 30-50 ms that the UI
// thread would otherwise spend when the renewal's page imports QtWebEngine
// (TASK-0492). Opening its QML plugin opens Qt WebEngine with it; the QML
// import then finds them loaded. They stay open, as after any web page.
// True once they are (false where the plugin isn't at Qt's QML path, as in
// a bundle that moved it: the import then loads them as before).
extern "C" bool ost_webengine_preload() noexcept
{
    static std::atomic<bool> loaded {false};
    if (loaded.load())
        return true;
    const QByteArray plugin =
#if defined(__APPLE__)
            (QLibraryInfo::path(QLibraryInfo::QmlImportsPath)
             + QStringLiteral("/QtWebEngine/libqtwebenginequickplugin.dylib"))
#else
            (QLibraryInfo::path(QLibraryInfo::QmlImportsPath)
             + QStringLiteral("/QtWebEngine/libqtwebenginequickplugin.so"))
#endif
                    .toLocal8Bit();
    // (RTLD_NOW: their symbols bound here too, not one by one on the UI
    // thread as the first view calls them.)
    if (dlopen(plugin.constData(), RTLD_NOW | RTLD_LOCAL))
        loaded.store(true);
    return loaded.load();
}

#include <QtCore/QList>
#include <QtCore/QSet>
#include <QtGui/QGuiApplication>
#include <QtQml/QQmlApplicationEngine>

// Quitting in order (TASK-0510). A WebEngineView's runJavaScript (and
// printToPdf) reply calls qmlEngine(view)->toScriptValue(result), and Qt
// WebEngine delivers the replies still queued in Chromium whenever a web
// profile goes (~ProfileAdapter flushes Chromium's UI messages) and when
// the application goes. Destroying the QML engine deleted the main
// window, which first ends the QML context of everything in it and then
// deletes its children: the shared web profile (Main.qml's
// WebEngineProfilePrototype) went before the views, its flush delivered a
// reply to a view whose context had ended, and qmlEngine() was null: a
// segfault at 0x10 in QJSEngine::create (libQt6Qml), on 1 in 3 to 1 in 20
// quits. OST's views poll their pages with runJavaScript (the video
// filter host every 250 ms, Loop, Copilot, web apps), so a reply is often
// on its way as OST quits. So the quit goes in order:
//  1. (the QML engine still alive) the deleteLater()s pending when the
//     event loop ended are done, and the web profiles are deleted, which
//     closes every page on them (Qt WebEngine releases a profile's views
//     first, as it does when the engine deletes the profile) and delivers
//     Chromium's pending replies while QML can still take them;
//  2. the QML engine goes (no profile is left to flush in between);
//  3. views that outlived it are deleted, so none is left when the
//     application goes and Qt WebEngine flushes for the last time.
namespace {
QList<QPointer<QObject>> quitViews;

void noteWeb(QObject *o, QSet<QObject *> &seen, QList<QPointer<QObject>> &profiles)
{
    if (!o || seen.contains(o))
        return;
    seen.insert(o);
    if (o->inherits("QQuickWebEngineView"))
        quitViews.append(o);
    // A WebEngineProfilePrototype owns the profile it makes (deleting the
    // profile itself would leave it a dangling pointer).
    else if (o->inherits("QQuickWebEngineProfilePrototype"))
        profiles.append(o);
    for (QObject *c : o->children())
        noteWeb(c, seen, profiles);
    // Items shown in another item (a Loader's, a window's) are its child
    // items, not always its QObject children.
    if (auto *item = qobject_cast<QQuickItem *>(o))
        for (QQuickItem *c : item->childItems())
            noteWeb(c, seen, profiles);
}
} // namespace

// Step 1, after the event loop has ended and before the QML engine is
// destroyed. `views` gets how many web views there are, `profiles` how
// many web profiles were closed.
extern "C" void ost_quit_web_begin(void *engine, int *views, int *profiles) noexcept
{
    QCoreApplication::sendPostedEvents(nullptr, QEvent::DeferredDelete);
    quitViews.clear();
    QList<QPointer<QObject>> prototypes;
    QSet<QObject *> seen;
    auto *e = static_cast<QQmlApplicationEngine *>(engine);
    noteWeb(e, seen, prototypes);
    for (QObject *o : e->rootObjects())
        noteWeb(o, seen, prototypes);
    // Windows made from script (pop-outs, app windows) have no parent.
    for (QWindow *w : QGuiApplication::allWindows()) {
        noteWeb(w, seen, prototypes);
        if (auto *qw = qobject_cast<QQuickWindow *>(w))
            noteWeb(qw->contentItem(), seen, prototypes);
    }
    int closed = 0;
    for (const QPointer<QObject> &p : std::as_const(prototypes))
        if (p) {
            ++closed;
            delete p.data();
        }
    // What closing the profiles handed to deleteLater() (pages, adapters).
    QCoreApplication::sendPostedEvents(nullptr, QEvent::DeferredDelete);
    if (views)
        *views = int(quitViews.size());
    if (profiles)
        *profiles = closed;
}

// Step 3, after the QML engine is destroyed and before the application
// is. Returns how many views had outlived the engine.
extern "C" int ost_quit_web_finish() noexcept
{
    int left = 0;
    for (const QPointer<QObject> &v : std::as_const(quitViews))
        if (v) {
            ++left;
            delete v.data();
        }
    quitViews.clear();
    QCoreApplication::sendPostedEvents(nullptr, QEvent::DeferredDelete);
    return left;
}

// Type text into the window of `item` (a KeyTyper) as real key presses:
// what has focus there (a web view) gets them as typing.
extern "C" void ost_type_keys(void *item, const char *utf8) noexcept
{
    auto *it = static_cast<QQuickItem *>(item);
    // A key (Escape, Return) can close the window, and delete it, while
    // the rest are still to be sent: the guard notices.
    QPointer<QQuickWindow> window = it ? it->window() : nullptr;
    if (!window || !utf8)
        return;
    for (const QChar c : QString::fromUtf8(utf8)) {
        if (!window)
            return;
        int key = c.toUpper().unicode();
        QString text(c);
        Qt::KeyboardModifiers mods = Qt::NoModifier;
        if (c == u'\u0001') {
            // Ctrl+End: to the end of the document.
            key = Qt::Key_End;
            mods = Qt::ControlModifier;
            text.clear();
        } else if (c == u'\u0002') {
            // Shift+Home: select to the start of the line.
            key = Qt::Key_Home;
            mods = Qt::ShiftModifier;
            text.clear();
        } else if (c == u'\u0003') {
            // Shift+F10: the context menu.
            key = Qt::Key_F10;
            mods = Qt::ShiftModifier;
            text.clear();
        } else if (c == u'\u0016') {
            // Ctrl+V: paste.
            key = Qt::Key_V;
            mods = Qt::ControlModifier;
            text.clear();
        } else if (c == u'\u001a') {
            // Ctrl+Z: undo.
            key = Qt::Key_Z;
            mods = Qt::ControlModifier;
            text.clear();
        } else if (c == u'\u001b') {
            key = Qt::Key_Escape;
            text = QStringLiteral("\x1b");
        } else if (c == u'\b') {
            key = Qt::Key_Backspace;
            text = QStringLiteral("\b");
        } else if (c == u'\n') {
            key = Qt::Key_Return;
            text = QStringLiteral("\r");
        } else if (c == u'/') {
            key = Qt::Key_Slash;
        } else if (c == u' ') {
            key = Qt::Key_Space;
        }
        QKeyEvent press(QEvent::KeyPress, key, mods, text);
        QCoreApplication::sendEvent(window, &press);
        if (!window)
            return;
        QKeyEvent release(QEvent::KeyRelease, key, mods, text);
        QCoreApplication::sendEvent(window, &release);
    }
}

// Drag the mouse with the left button held across `item`'s window, from
// (x1, y1) to (x2, y2) in the item's coordinates, as a mouse would (a
// press, moves, a release): a text selection in a web view. Only this
// window gets the events.
extern "C" void ost_mouse_drag(void *item, double x1, double y1, double x2, double y2) noexcept
{
    auto *it = static_cast<QQuickItem *>(item);
    QQuickWindow *window = it ? it->window() : nullptr;
    if (!window)
        return;
    // Spread over time as a hand does (press, eight moves, release, 30 ms
    // apart): sent all at once, the page can see the press and release in
    // one frame and miss the drag.
    QPointer<QQuickItem> guard(it);
    auto send = [guard](QEvent::Type type, QPointF local, Qt::MouseButton button, Qt::MouseButtons buttons) {
        QQuickWindow *w = guard ? guard->window() : nullptr;
        if (!w)
            return;
        const QPointF scene = guard->mapToScene(local);
        QMouseEvent e(type, scene, scene, w->mapToGlobal(scene), button, buttons, Qt::NoModifier);
        QCoreApplication::sendEvent(w, &e);
    };
    send(QEvent::MouseMove, QPointF(x1, y1), Qt::NoButton, Qt::NoButton);
    QTimer::singleShot(30, window,
                       [=] { send(QEvent::MouseButtonPress, QPointF(x1, y1), Qt::LeftButton, Qt::LeftButton); });
    for (int i = 1; i <= 8; ++i)
        QTimer::singleShot(30 + 30 * i, window, [=] {
            send(QEvent::MouseMove, QPointF(x1 + (x2 - x1) * i / 8, y1 + (y2 - y1) * i / 8), Qt::NoButton,
                 Qt::LeftButton);
        });
    QTimer::singleShot(30 + 30 * 9 + 60, window,
                       [=] { send(QEvent::MouseButtonRelease, QPointF(x2, y2), Qt::LeftButton, Qt::NoButton); });
}

// Move the mouse to (x, y) in `item`'s coordinates (`press`: 0 none, 1
// press the left button there, 2 release it): the window's items see a
// hover, or a click from a press and a release. Only this window gets them.
extern "C" void ost_mouse_move(void *item, double x, double y, int press) noexcept
{
    auto *it = static_cast<QQuickItem *>(item);
    QQuickWindow *window = it ? it->window() : nullptr;
    if (!window)
        return;
    static quint64 stamp = 1;
    stamp += 20;
    const QPointF scene = it->mapToScene(QPointF(x, y));
    const QEvent::Type type = press == 1 ? QEvent::MouseButtonPress
            : press == 2                 ? QEvent::MouseButtonRelease
                                         : QEvent::MouseMove;
    const Qt::MouseButton button = press ? Qt::LeftButton : Qt::NoButton;
    const Qt::MouseButtons buttons = press == 1 ? Qt::LeftButton : Qt::NoButton;
    QMouseEvent e(type, scene, scene, window->mapToGlobal(scene), button, buttons, Qt::NoModifier);
    e.setTimestamp(stamp);
    QCoreApplication::sendEvent(window, &e);
}
