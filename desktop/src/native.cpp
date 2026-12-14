// Small native helpers cxx-qt-lib has no binding for.
#include <QtCore/QLocale>
#include <QtCore/QMimeData>
#include <QtCore/QThread>
#include <QtGui/QClipboard>
#include <QtGui/QGuiApplication>
#include <cstring>

// Qt's GUI objects (the clipboard, windows, items) belong to the GUI
// thread. Every Rust caller is on it (cxx-qt invokables, qt.queue
// closures); a call from any other thread is refused instead of racing
// the event loop (docs/security/unsafe-audit.md).
static bool onGuiThread()
{
    const auto *app = QCoreApplication::instance();
    return app && QThread::currentThread() == app->thread();
}

// Put `text` on the clipboard with an HTML form, as Teams copies links
// (the HTML carries the name the link reads as).
extern "C" void ost_set_clipboard(const char *text, const char *html) noexcept
{
    if (!onGuiThread())
        return;
    auto *mime = new QMimeData;
    mime->setText(QString::fromUtf8(text));
    if (html && *html)
        mime->setHtml(QString::fromUtf8(html));
    QGuiApplication::clipboard()->setMimeData(mime);
}

#include <QtGui/QImage>

// Put the picture in `path` on the clipboard (Report a problem's
// screenshot, to paste into the GitHub issue). Whether it could be read.
extern "C" bool ost_set_clipboard_image(const char *path) noexcept
{
    if (!onGuiThread())
        return false;
    QImage image(QString::fromUtf8(path));
    if (image.isNull())
        return false;
    QGuiApplication::clipboard()->setImage(image);
    return true;
}

// Save the clipboard's picture as a PNG at `path` (pasting a screenshot
// into Report a problem). Whether there was one.
extern "C" bool ost_save_clipboard_image(const char *path) noexcept
{
    if (!onGuiThread())
        return false;
    const QImage image = QGuiApplication::clipboard()->image();
    return !image.isNull() && image.save(QString::fromUtf8(path), "PNG");
}

#include <QtCore/QMimeData>

// A picture pasted into the compose box: when the clipboard holds a
// picture and no text, save it as a PNG at `path` and give its size.
// 1 saved, 0 no picture to paste (text goes in as text), -1 a picture
// that couldn't be read or saved.
extern "C" int ost_save_clipboard_picture(const char *path, int *width, int *height) noexcept
{
    if (!onGuiThread())
        return -1;
    const QMimeData *mime = QGuiApplication::clipboard()->mimeData();
    if (!mime || !mime->hasImage() || mime->hasText())
        return 0;
    const QImage image = qvariant_cast<QImage>(mime->imageData());
    if (!path || !width || !height)
        return -1;
    if (image.isNull() || !image.save(QString::fromUtf8(path), "PNG"))
        return -1;
    *width = image.width();
    *height = image.height();
    return 1;
}

// The picture at `path` scaled to fit `side` x `side`, as RGBA bytes into
// `out` (room for `cap`), its size in `width` / `height`. Whether it could
// be read.
extern "C" bool ost_image_rgba(const char *path, int side, unsigned char *out, size_t cap, int *width,
                               int *height) noexcept
{
    if (!path || !out || !width || !height || side <= 0)
        return false;
    QImage image(QString::fromUtf8(path));
    if (image.isNull())
        return false;
    image = image.scaled(side, side, Qt::KeepAspectRatio, Qt::SmoothTransformation)
                    .convertToFormat(QImage::Format_RGBA8888);
    const size_t need = size_t(image.width()) * size_t(image.height()) * 4;
    if (need > cap)
        return false;
    for (int y = 0; y < image.height(); ++y)
        memcpy(out + size_t(y) * size_t(image.width()) * 4, image.constScanLine(y), size_t(image.width()) * 4);
    *width = image.width();
    *height = image.height();
    return true;
}

#include <QtGui/QFont>
#include <QtGui/QFontMetricsF>
#include <QtGui/QIcon>
#include <QtGui/QImage>
#include <QtGui/QImageReader>
#include <QtGui/QPainter>
#include <QtGui/QPixmap>
#include <QtGui/QWindow>

// Teams' taskbar badge (Windows' overlay on the taskbar button, measured
// on winpc, 2026-11-08): a 16 px overlay on the 24 px icon, bottom-right.
// With anything unread it is the count on a #C42B1C circle in white
// (Windows' numeric badge: 1-99, then "99+"); with nothing unread it is
// your presence glyph in a white ring (Away #EAA300, Busy and Do not
// disturb #C50F1F). OST draws the same overlay into its window icon at
// each size, so taskbars that show a window's own icon (KDE via
// xdg-toplevel-icon, X11 via _NET_WM_ICON) show it as Teams' does.
static QImage ost_badged_icon(const QImage &logo, int size, int count, const QString &kind)
{
    QImage img(size, size, QImage::Format_ARGB32_Premultiplied);
    img.fill(Qt::transparent);
    QPainter p(&img);
    p.setRenderHint(QPainter::Antialiasing);
    p.setRenderHint(QPainter::SmoothPixmapTransform);
    // Windows sets the 16 px overlay 1.33 px past the 24 px icon's
    // bottom-right corner (measured at 150%: 24 px circle, 36 px icon):
    // the logo takes 22.67/24 of the canvas, the overlay the corner.
    const qreal logoSize = size * 22.67 / 24.0;
    p.drawImage(QRectF(0, 0, logoSize, logoSize), logo);
    const qreal d = size * 16.0 / 24.0;
    if (count > 0) {
        const QString text = count > 99 ? QStringLiteral("99+") : QString::number(count);
        QFont f(QStringLiteral("OST Sans"));
        f.setPixelSize(qMax(6, qRound(d * 0.56)));
        f.setWeight(QFont::Normal);
        const qreal tw = QFontMetricsF(f).horizontalAdvance(text);
        const qreal w = qMax(d, tw + d * 0.5);
        const QRectF r(size - w, size - d, w, d);
        p.setPen(Qt::NoPen);
        p.setBrush(QColor(0xC4, 0x2B, 0x1C));
        p.drawRoundedRect(r, d / 2, d / 2);
        p.setPen(Qt::white);
        p.setFont(f);
        p.drawText(r, Qt::AlignCenter, text);
    } else if (!kind.isEmpty() && kind != QLatin1String("unknown")) {
        QColor ink(0x61, 0x61, 0x61);
        if (kind == QLatin1String("available"))
            ink = QColor(0x13, 0xA1, 0x0E);
        else if (kind == QLatin1String("away"))
            ink = QColor(0xEA, 0xA3, 0x00);
        else if (kind == QLatin1String("busy") || kind == QLatin1String("dnd"))
            ink = QColor(0xC5, 0x0F, 0x1F);
        else if (kind == QLatin1String("oof"))
            ink = QColor(0xC2, 0x39, 0xB3);
        // The white ring, then the glyph inside it, tinted.
        const QRectF outer(size - d, size - d, d, d);
        p.setPen(Qt::NoPen);
        p.setBrush(Qt::white);
        p.drawEllipse(outer);
        const qreal ring = qMax(1.0, d / 16.0);
        const int g = qMax(1, int(d - 2 * ring));
        QImageReader reader(QStringLiteral(":/qt/qml/com/ost/desktop/assets/icons/presence-%1-16.svg").arg(kind));
        reader.setScaledSize(QSize(g, g));
        QImage glyph = reader.read();
        if (!glyph.isNull()) {
            glyph = glyph.convertToFormat(QImage::Format_ARGB32_Premultiplied);
            QPainter gp(&glyph);
            gp.setCompositionMode(QPainter::CompositionMode_SourceIn);
            gp.fillRect(glyph.rect(), ink);
            gp.end();
            p.drawImage(QPointF(size - d + ring, size - d + ring), glyph);
        }
    }
    p.end();
    return img;
}

extern "C" void ost_set_taskbar_badge(int count, const char *kind) noexcept
{
    if (!onGuiThread())
        return;
    static const QImage logo(QStringLiteral(":/qt/qml/com/ost/desktop/assets/logo.png"));
    if (logo.isNull())
        return;
    const QString k = QString::fromUtf8(kind ? kind : "");
    QIcon icon;
    for (int size : {16, 22, 24, 32, 48, 64, 96, 128, 256})
        icon.addPixmap(QPixmap::fromImage(ost_badged_icon(logo, size, count, k)));
    QGuiApplication::setWindowIcon(icon);
    for (QWindow *w : QGuiApplication::topLevelWindows())
        w->setIcon(icon);
#ifdef OST_TEST_HARNESS
    // OST_DUMP_BADGE=<dir> (test-harness builds): save the 24 and 64 px
    // icons (diagnostics).
    const QByteArray dump = qgetenv("OST_DUMP_BADGE");
    if (!dump.isEmpty()) {
        for (int size : {24, 64})
            ost_badged_icon(logo, size, count, k)
                    .save(QStringLiteral("%1/badge-%2-%3-%4.png")
                                  .arg(QString::fromLocal8Bit(dump))
                                  .arg(count)
                                  .arg(k)
                                  .arg(size));
    }
#endif
}

#include <QtCore/QStringList>
#include <QtGui/QDesktopServices>

// Settings ▸ Files and links ▸ "Always open web links in:": every http(s)
// link that reaches QDesktopServices (a web view's external link) goes to
// the backend's openWebLink, which starts the chosen browser. QML opens
// links through backend.openExternal, never QDesktopServices.
//
// Defense in depth for issue #34: Qt has no catch-all handler, so every
// other scheme this desktop would start an app for (file:, network
// shares, the custom schemes installed apps registered; newline-separated
// in `refused`, link_gate.rs) gets the backend's refuseLink, which logs
// and drops it instead of handing it to xdg-open.
extern "C" void ost_install_link_handler(QObject *backend, const char *refused) noexcept
{
    if (!onGuiThread())
        return;
    QDesktopServices::setUrlHandler(QStringLiteral("http"), backend, "openWebLink");
    QDesktopServices::setUrlHandler(QStringLiteral("https"), backend, "openWebLink");
    const QStringList schemes = QString::fromUtf8(refused ? refused : "").split(QLatin1Char('\n'), Qt::SkipEmptyParts);
    for (const QString &scheme : schemes)
        QDesktopServices::setUrlHandler(scheme, backend, "refuseLink");
}

// A translation language ("de", "fr-ca", "sr-latn") as Teams lists it under
// Settings ▸ General ▸ Translation: its usual locale named in itself and in
// English, as "Deutsch (Deutschland)\tGerman (Germany)". 0 (nothing
// written) when the locale data doesn't know the language.
extern "C" size_t ost_language_display(const char *code, char *out, size_t cap) noexcept
{
    const QString c = QString::fromUtf8(code);
    const QStringList parts = c.split(QLatin1Char('-'));
    // A second part must be a script or a region (not "chs").
    if (parts.size() > 2 || (parts.size() == 2 && parts[1].size() != 2 && parts[1].size() != 4))
        return 0;
    const QLocale loc(c);
    if (loc.language() == QLocale::C || loc.language() == QLocale::AnyLanguage)
        return 0;
    if (QLocale::languageToCode(loc.language()) != parts[0].toLower())
        return 0;
    // The language's plain name: the locale's own may be a dialect's
    // ("American English", "français canadien"); the plain one is the
    // shortest of the language's locale names inside it ("English",
    // "français"), never another dialect ("Vlaams" for Nederlands).
    const QString own = loc.nativeLanguageName();
    QString native = own;
    for (const QLocale &l : QLocale::matchingLocales(loc.language(), loc.script(), QLocale::AnyTerritory)) {
        const QString n = l.nativeLanguageName();
        if (!n.isEmpty() && n.size() < native.size() && own.contains(n, Qt::CaseInsensitive))
            native = n;
    }
    if (!native.isEmpty())
        native[0] = native[0].toUpper();
    const QString nativeRegion = loc.nativeTerritoryName();
    const QString english = QLocale::languageToString(loc.language());
    const QString region = QLocale::territoryToString(loc.territory());
    if (native.isEmpty() || english.isEmpty())
        return 0;
    const QString text = native
            + (nativeRegion.isEmpty() ? QString() : QStringLiteral(" (") + nativeRegion + QLatin1Char(')'))
            + QLatin1Char('\t') + english
            + (region.isEmpty() ? QString() : QStringLiteral(" (") + region + QLatin1Char(')'));
    const QByteArray b = text.toUtf8();
    if (size_t(b.size()) >= cap)
        return 0;
    memcpy(out, b.constData(), size_t(b.size()));
    return size_t(b.size());
}

// Quit the application (Teams' Save and restart and Sign out: main.rs
// starts OST again, or removes a signed-out account's profile). exit(), not
// quit(): Qt 6's quit() first asks every window to close, and the main
// window's close only hides it while "keep running" is on, so the app
// never quit.
extern "C" void ost_quit_application() noexcept
{
    if (!onGuiThread())
        return;
    QGuiApplication::exit(0);
}

#include <QtCore/QMargins>
#include <QtCore/QPointer>
#include <QtGui/QScreen>
#include <QtGui/qguiapplication_platform.h>
#include <cstdint>
#include <cstdlib>
#include <dlfcn.h>

// Teams' notification banners (its "custom notifications" window, measured
// on winpc 2026-11-15): a 372-wide window flush with the screen's left or
// right edge and 90 px from the top or bottom of its work area, in the
// corner Settings ▸ Notifications ▸ Position on the screen picks. On X11
// OST moves its banner window there. A Wayland client can't place its own
// windows; there the window becomes a wlr-layer-shell surface anchored to
// that corner, through KDE's LayerShellQt when it is installed (its 6.x
// library, loaded at run time, so OST doesn't need it to build or run).
namespace {
struct LayerShell
{
    void *(*get)(QWindow *);
    void (*setAnchors)(void *, int);
    void (*setMargins)(void *, const QMargins &);
    void (*setLayer)(void *, int);
    void (*setKeyboardInteractivity)(void *, int);
    void (*setActivateOnShow)(void *, bool);
    void (*setScope)(void *, const QString &);
    // (Optional: older LayerShellQt may lack them.)
    void (*setExclusiveZone)(void *, int32_t);
    void (*setScreenConfiguration)(void *, int);
    // (LayerShellQt 6.6: an explicit output, and not the active one.)
    void (*setScreen)(void *, QScreen *);
    void (*setWantsToBeOnActiveScreen)(void *, bool);
};

// GNOME's compositor has no layer shell.
bool gnome_family()
{
    const QByteArray d = qgetenv("XDG_CURRENT_DESKTOP").toLower();
    return d.contains("gnome") || d.contains("unity") || d.contains("pantheon");
}

// The Wayland globals the banners need, read through one registry of our own
// on a queue of our own, through libwayland-client's exported calls (already
// loaded by Qt's Wayland plugin). A registry's resource on the compositor's
// side lives until the client disconnects, so it's made once for the process
// and kept: whether the compositor offers wlr-layer-shell
// (zwlr_layer_shell_v1), and KDE Plasma's output order (kde_output_order_v1),
// kept current from its events.
struct WlRegistryListener
{
    void (*global)(void *, void *, uint32_t, const char *, uint32_t);
    void (*global_remove)(void *, void *, uint32_t);
};
struct WlMessage
{
    const char *name;
    const char *signature;
    const void **types;
};
struct WlInterface
{
    const char *name;
    int version;
    int method_count;
    const WlMessage *methods;
    int event_count;
    const WlMessage *events;
};
struct OutputOrderListener
{
    void (*output)(void *, void *, const char *);
    void (*done)(void *, void *);
};
const void *wl_no_types[] = {nullptr};
const WlMessage output_order_requests[] = {{"destroy", "", wl_no_types}};
const WlMessage output_order_events[] = {{"output", "s", wl_no_types}, {"done", "", wl_no_types}};
const WlInterface output_order_interface = {"kde_output_order_v1", 1, 1, output_order_requests, 2, output_order_events};
struct WaylandGlobals
{
    void *display = nullptr;
    void *queue = nullptr;
    void *output_order = nullptr;
    bool layer_shell = false;
    // The outputs in KDE's order as of its last "done", and those named since.
    QStringList order, order_pending;
    int (*dispatch_queue_pending)(void *, void *) = nullptr;
    void *(*marshal_constructor_versioned)(void *, uint32_t, const void *, uint32_t, ...) = nullptr;
    int (*add_listener)(void *, void (**)(void), void *) = nullptr;
};
const OutputOrderListener output_order_listener {
        [](void *data, void *, const char *output) {
            if (output)
                static_cast<WaylandGlobals *>(data)->order_pending.append(QString::fromUtf8(output));
        },
        [](void *data, void *) {
            auto *g = static_cast<WaylandGlobals *>(data);
            g->order = g->order_pending;
            g->order_pending.clear();
        },
};
const WlRegistryListener globals_listener {
        [](void *data, void *registry, uint32_t name, const char *interface, uint32_t) {
            auto *g = static_cast<WaylandGlobals *>(data);
            if (!interface)
                return;
            if (std::strcmp(interface, "zwlr_layer_shell_v1") == 0)
                g->layer_shell = true;
            if (std::strcmp(interface, output_order_interface.name) == 0 && !g->output_order) {
                // wl_registry.bind is request 0: (name, interface name, version, new_id).
                g->output_order = g->marshal_constructor_versioned(registry, 0, &output_order_interface, 1, name,
                                                                   output_order_interface.name, 1, nullptr);
                if (g->output_order)
                    g->add_listener(g->output_order,
                                    reinterpret_cast<void (**)(void)>(
                                            const_cast<OutputOrderListener *>(&output_order_listener)),
                                    g);
            }
        },
        [](void *, void *, uint32_t) {
            // (A global went away: an output; KDE's order names what's left.)
        },
};
// Null off Wayland, or where libwayland-client's calls aren't there.
WaylandGlobals *wayland_globals()
{
    static WaylandGlobals *globals = []() -> WaylandGlobals * {
#if QT_CONFIG(wayland)
        auto *wa = qGuiApp ? qGuiApp->nativeInterface<QNativeInterface::QWaylandApplication>() : nullptr;
        void *display = wa ? static_cast<void *>(wa->display()) : nullptr;
        if (!display)
            return nullptr;
        void *lib = dlopen("libwayland-client.so.0", RTLD_NOW | RTLD_NOLOAD);
        if (!lib)
            lib = dlopen("libwayland-client.so.0", RTLD_NOW);
        if (!lib)
            return nullptr;
        auto create_queue = reinterpret_cast<void *(*)(void *)>(dlsym(lib, "wl_display_create_queue"));
        auto create_wrapper = reinterpret_cast<void *(*)(void *)>(dlsym(lib, "wl_proxy_create_wrapper"));
        auto set_queue = reinterpret_cast<void (*)(void *, void *)>(dlsym(lib, "wl_proxy_set_queue"));
        auto marshal_constructor = reinterpret_cast<void *(*)(void *, uint32_t, const void *, ...)>(
                dlsym(lib, "wl_proxy_marshal_constructor"));
        auto roundtrip_queue = reinterpret_cast<int (*)(void *, void *)>(dlsym(lib, "wl_display_roundtrip_queue"));
        auto wrapper_destroy = reinterpret_cast<void (*)(void *)>(dlsym(lib, "wl_proxy_wrapper_destroy"));
        auto queue_destroy = reinterpret_cast<void (*)(void *)>(dlsym(lib, "wl_event_queue_destroy"));
        const void *registry_interface = dlsym(lib, "wl_registry_interface");
        auto *g = new WaylandGlobals;
        g->display = display;
        g->dispatch_queue_pending
                = reinterpret_cast<int (*)(void *, void *)>(dlsym(lib, "wl_display_dispatch_queue_pending"));
        g->marshal_constructor_versioned = reinterpret_cast<void *(*)(void *, uint32_t, const void *, uint32_t, ...)>(
                dlsym(lib, "wl_proxy_marshal_constructor_versioned"));
        g->add_listener
                = reinterpret_cast<int (*)(void *, void (**)(void), void *)>(dlsym(lib, "wl_proxy_add_listener"));
        if (!create_queue || !create_wrapper || !set_queue || !marshal_constructor || !roundtrip_queue
            || !wrapper_destroy || !queue_destroy || !registry_interface || !g->dispatch_queue_pending
            || !g->marshal_constructor_versioned || !g->add_listener) {
            delete g;
            return nullptr;
        }
        g->queue = create_queue(display);
        void *wrapper = create_wrapper(display);
        if (!g->queue || !wrapper) {
            if (wrapper)
                wrapper_destroy(wrapper);
            if (g->queue)
                queue_destroy(g->queue);
            delete g;
            return nullptr;
        }
        set_queue(wrapper, g->queue);
        // wl_display.get_registry is request 1; its new_id argument is null.
        void *registry = marshal_constructor(wrapper, 1, registry_interface, nullptr);
        wrapper_destroy(wrapper);
        if (!registry) {
            queue_destroy(g->queue);
            delete g;
            return nullptr;
        }
        g->add_listener(registry,
                        reinterpret_cast<void (**)(void)>(const_cast<WlRegistryListener *>(&globals_listener)), g);
        // The globals, then the bound output order's first list. Kept for the
        // process (the registry and the order object stay on our queue).
        roundtrip_queue(display, g->queue);
        roundtrip_queue(display, g->queue);
        return g;
#else
        return nullptr;
#endif
    }();
    return globals;
}

// Whether the Wayland compositor offers wlr-layer-shell. A compositor without
// it (Weston, WSLg's) would make every "layer" window an ordinary one that it
// focuses when mapped: a banner that steals the keyboard.
bool compositor_has_layer_shell()
{
    const WaylandGlobals *g = wayland_globals();
    return g && g->layer_shell;
}

// The desktop's primary output on KDE Plasma (Wayland): the first output its
// kde_output_order_v1 names (System Settings' "Primary"; Qt doesn't read it,
// so QGuiApplication::primaryScreen() is just the first output there). The
// order's events that Qt's event thread has read since are applied first (the
// order can change); empty where the compositor doesn't offer it.
QString kde_primary_output()
{
    WaylandGlobals *g = wayland_globals();
    if (!g)
        return {};
    g->dispatch_queue_pending(g->display, g->queue);
    return g->order.isEmpty() ? QString() : g->order.first();
}

// The desktop's primary screen, as Teams uses Windows' primary monitor for
// its toasts: KDE Plasma's primary (its output order) on Wayland; on other
// Wayland compositors (Hyprland, Sway, ...), which have no primary output,
// the leftmost one (then the topmost), since Qt's primaryScreen() there is
// only the first output the compositor announced; on X11 RandR's primary
// (Qt's primaryScreen()). `rule` names the rule that picked it.
QScreen *desktop_primary_screen(QString *rule = nullptr)
{
    if (QGuiApplication::platformName().startsWith(QLatin1String("wayland"))) {
        const QString name = kde_primary_output();
        if (!name.isEmpty())
            for (QScreen *sc : QGuiApplication::screens())
                if (sc && sc->name() == name) {
                    if (rule)
                        *rule = QStringLiteral("KDE's primary output");
                    return sc;
                }
        QScreen *left = nullptr;
        for (QScreen *sc : QGuiApplication::screens()) {
            if (!sc)
                continue;
            const QPoint p = sc->geometry().topLeft(), q = left ? left->geometry().topLeft() : QPoint();
            if (!left || p.x() < q.x() || (p.x() == q.x() && p.y() < q.y()))
                left = sc;
        }
        if (left) {
            if (rule)
                *rule = QStringLiteral("leftmost output");
            return left;
        }
    }
    if (rule)
        *rule = QStringLiteral("Qt's primary screen");
    return QGuiApplication::primaryScreen();
}

// LayerShellQt, where the compositor has a layer shell: never on GNOME
// (and its relatives), even with the library installed, or every window
// made a layer-shell surface (the banner, Sharing control bar, Annotate)
// would never show there; nor where the compositor offers none.
const LayerShell *layer_shell()
{
    if (gnome_family())
        return nullptr;
    if (QGuiApplication::platformName().startsWith(QLatin1String("wayland")) && !compositor_has_layer_shell())
        return nullptr;
    static LayerShell ls {};
    static const bool ok = [] {
        void *lib = dlopen("libLayerShellQtInterface.so.6", RTLD_NOW | RTLD_GLOBAL);
        if (!lib)
            return false;
        auto sym = [lib](const char *name) { return dlsym(lib, name); };
        ls.get = reinterpret_cast<void *(*)(QWindow *)>(sym("_ZN12LayerShellQt6Window3getEP7QWindow"));
        ls.setAnchors = reinterpret_cast<void (*)(void *, int)>(
                sym("_ZN12LayerShellQt6Window10setAnchorsE6QFlagsINS0_6AnchorEE"));
        ls.setMargins = reinterpret_cast<void (*)(void *, const QMargins &)>(
                sym("_ZN12LayerShellQt6Window10setMarginsERK8QMargins"));
        ls.setLayer = reinterpret_cast<void (*)(void *, int)>(sym("_ZN12LayerShellQt6Window8setLayerENS0_5LayerE"));
        ls.setKeyboardInteractivity = reinterpret_cast<void (*)(void *, int)>(
                sym("_ZN12LayerShellQt6Window24setKeyboardInteractivityENS0_21KeyboardInteractivityE"));
        ls.setActivateOnShow
                = reinterpret_cast<void (*)(void *, bool)>(sym("_ZN12LayerShellQt6Window17setActivateOnShowEb"));
        ls.setScope = reinterpret_cast<void (*)(void *, const QString &)>(
                sym("_ZN12LayerShellQt6Window8setScopeERK7QString"));
        ls.setExclusiveZone
                = reinterpret_cast<void (*)(void *, int32_t)>(sym("_ZN12LayerShellQt6Window16setExclusiveZoneEi"));
        ls.setScreenConfiguration = reinterpret_cast<void (*)(void *, int)>(
                sym("_ZN12LayerShellQt6Window22setScreenConfigurationENS0_19ScreenConfigurationE"));
        ls.setScreen
                = reinterpret_cast<void (*)(void *, QScreen *)>(sym("_ZN12LayerShellQt6Window9setScreenEP7QScreen"));
        ls.setWantsToBeOnActiveScreen = reinterpret_cast<void (*)(void *, bool)>(
                sym("_ZN12LayerShellQt6Window26setWantsToBeOnActiveScreenEb"));
        return ls.get && ls.setAnchors && ls.setMargins && ls.setLayer && ls.setKeyboardInteractivity
                && ls.setActivateOnShow && ls.setScope;
    }();
    return ok ? &ls : nullptr;
}

QWindow *window_titled(const char *title)
{
    if (!title)
        return nullptr;
    const QString t = QString::fromUtf8(title);
    for (QWindow *w : QGuiApplication::allWindows())
        if (w && w->title() == t)
            return w;
    return nullptr;
}

// X11: the window you were typing in when a banner took the keyboard, given
// the keyboard back when the banner lets it go. Qt moves the keyboard to a
// window itself (SetInputFocus) only when it takes it from one of that
// window's transients, and the banner is the main window's transient only
// while it holds the keyboard (NotificationBanners.qml; issue #401), which
// ends as it lets go; otherwise Qt asks the window manager
// (_NET_ACTIVE_WINDOW), which still counts the main window as active (the
// banner is override-redirect) and does nothing, so the keys went nowhere.
// Moving the keyboard between our own windows while one of them holds it is
// ours to do (ICCCM 4.1.7).
QPointer<QWindow> &banner_keys_from()
{
    static QPointer<QWindow> from;
    return from;
}
void x11_give_keyboard(QWindow *to, QWindow *from)
{
#if QT_CONFIG(xcb)
    auto *x11 = qGuiApp ? qGuiApp->nativeInterface<QNativeInterface::QX11Application>() : nullptr;
    xcb_connection_t *c = x11 ? x11->connection() : nullptr;
    void *lib = c ? dlopen("libxcb.so.1", RTLD_NOW | RTLD_NOLOAD) : nullptr;
    if (!lib)
        return;
    struct XcbCookie
    {
        unsigned int sequence;
    };
    struct XcbInputFocusReply
    {
        uint8_t response_type;
        uint8_t revert_to;
        uint16_t sequence;
        uint32_t length;
        uint32_t focus;
    };
    struct XcbQueryTreeReply
    {
        uint8_t response_type;
        uint8_t pad0;
        uint16_t sequence;
        uint32_t length;
        uint32_t root;
        uint32_t parent;
    };
    auto get_input_focus = reinterpret_cast<XcbCookie (*)(xcb_connection_t *)>(dlsym(lib, "xcb_get_input_focus"));
    auto get_input_focus_reply = reinterpret_cast<XcbInputFocusReply *(*)(xcb_connection_t *, XcbCookie, void **)>(
            dlsym(lib, "xcb_get_input_focus_reply"));
    auto query_tree = reinterpret_cast<XcbCookie (*)(xcb_connection_t *, uint32_t)>(dlsym(lib, "xcb_query_tree"));
    auto query_tree_reply = reinterpret_cast<XcbQueryTreeReply *(*)(xcb_connection_t *, XcbCookie, void **)>(
            dlsym(lib, "xcb_query_tree_reply"));
    auto set_input_focus = reinterpret_cast<XcbCookie (*)(xcb_connection_t *, uint8_t, uint32_t, uint32_t)>(
            dlsym(lib, "xcb_set_input_focus"));
    auto flush = reinterpret_cast<int (*)(xcb_connection_t *)>(dlsym(lib, "xcb_flush"));
    if (!get_input_focus || !get_input_focus_reply || !query_tree || !query_tree_reply || !set_input_focus || !flush)
        return;
    // Only while the keyboard is still the banner's, or nobody's (None 0,
    // PointerRoot 1, or the root window it reverts to when the banner
    // unmaps first): Qt's focus window is null too when you switched to
    // another application, and that switch stands.
    const uint32_t banner = from ? static_cast<uint32_t>(from->winId()) : 0;
    XcbInputFocusReply *r = get_input_focus_reply(c, get_input_focus(c), nullptr);
    const uint32_t now = r ? r->focus : 0;
    std::free(r);
    uint32_t root = 0;
    if (now > 1 && now != banner) {
        XcbQueryTreeReply *t = query_tree_reply(c, query_tree(c, static_cast<uint32_t>(to->winId())), nullptr);
        root = t ? t->root : 0;
        std::free(t);
    }
    if (now > 1 && now != banner && now != root) {
        qInfo("banner keyboard: left where it went (window 0x%x)", now);
        return;
    }
    // (revert to the parent, as Qt's own; the current server time)
    set_input_focus(c, 2, static_cast<uint32_t>(to->winId()), 0);
    flush(c);
#else
    Q_UNUSED(to);
    Q_UNUSED(from);
#endif
}

} // namespace

// How OST can place its banner window: 2 on X11 (it moves it), 1 on
// Wayland with a layer shell, 0 where it can't (then the desktop's own
// notifications are used).
extern "C" int ost_banner_support() noexcept
{
    if (!onGuiThread())
        return 0;
    const QString p = QGuiApplication::platformName();
    if (p == QLatin1String("xcb"))
        return 2;
    if (p.startsWith(QLatin1String("wayland")) && !gnome_family() && layer_shell())
        return 1;
    return 0;
}

// Ready the window titled `title` before it is first shown: it appears
// without taking focus; on Wayland it becomes a layer-shell surface above
// windows that takes the keyboard only when clicked (the quick reply).
extern "C" bool ost_banner_prepare(const char *title) noexcept
{
    if (!onGuiThread())
        return false;
    QWindow *w = window_titled(title);
    if (!w || w->isVisible())
        return false;
    // X11: appear without taking focus from the window you're in.
    w->setProperty("_q_showWithoutActivating", true);
    const LayerShell *ls = layer_shell();
    if (!ls || !QGuiApplication::platformName().startsWith(QLatin1String("wayland")))
        return false;
    void *s = ls->get(w);
    if (!s)
        return false;
    // Above full-screen windows too: Teams 26334's toast shows over a
    // full-screen window on the primary monitor (testpc2, 2026-12-12), and
    // KWin keeps the top layer under one.
    ls->setLayer(s, 3); // LayerOverlay
    // No keyboard at all until you ask for it (ost_banner_keys): KWin
    // focuses an on-demand layer surface as it maps, which took the
    // keyboard from the window you type in.
    ls->setKeyboardInteractivity(s, 0); // KeyboardInteractivityNone
    ls->setActivateOnShow(s, false);
    ls->setScope(s, QStringLiteral("ost-notifications"));
    return true;
}

// Let the banner window titled `title` take the keyboard (`on`: Ctrl+Alt+T,
// a click in Send a quick reply) or refuse it again (Wayland layer shell).
// On X11, the window it took the keyboard from gets it back as it lets go,
// unless the keyboard has gone elsewhere already (a click in another
// window, a switch to another application).
extern "C" void ost_banner_keys(const char *title, bool on) noexcept
{
    if (!onGuiThread())
        return;
    QWindow *w = window_titled(title);
    if (QGuiApplication::platformName() == QLatin1String("xcb")) {
        QWindow *focus = QGuiApplication::focusWindow();
        if (on) {
            if (focus && focus != w)
                banner_keys_from() = focus;
            return;
        }
        QWindow *back = banner_keys_from();
        banner_keys_from() = nullptr;
        if (back && back->isVisible() && (!focus || focus == w))
            x11_give_keyboard(back, w);
        return;
    }
    const LayerShell *ls = layer_shell();
    if (!ls || !QGuiApplication::platformName().startsWith(QLatin1String("wayland")))
        return;
    void *s = w ? ls->get(w) : nullptr;
    if (s)
        ls->setKeyboardInteractivity(s, on ? 2 : 0); // OnDemand : None
}

// Put the window titled `title` in `corner` ("BR", "TR", "BL", "TL"),
// `margin` px from the top or bottom of the work area.
extern "C" void ost_banner_place(const char *title, const char *corner, int margin) noexcept
{
    if (!onGuiThread())
        return;
    QWindow *w = window_titled(title);
    if (!w || !corner)
        return;
    const QByteArray c(corner);
    const bool top = c.startsWith('T'), left = c.endsWith('L');
    // Teams' toasts show in the primary monitor's corner wherever the main
    // window is, and stay there when the window moves to another monitor
    // (Teams 26304 on testpc2 with two monitors, 2026-12-12; issue #401).
    QString rule;
    QScreen *primary = desktop_primary_screen(&rule);
    if (QGuiApplication::platformName() == QLatin1String("xcb")) {
        QScreen *screen = primary ? primary : w->screen();
        // No screen at all (every output unplugged): nowhere to put it.
        if (!screen)
            return;
        if (w->screen() != screen)
            w->setScreen(screen);
        const QRect area = screen->availableGeometry();
        const int x = left ? area.left() : area.right() + 1 - w->width();
        const int y = top ? area.top() + margin : area.bottom() + 1 - margin - w->height();
        w->setPosition(x, y);
        return;
    }
    // Only a Wayland window has a layer-shell surface to anchor.
    const LayerShell *ls = layer_shell();
    if (!ls || !QGuiApplication::platformName().startsWith(QLatin1String("wayland")))
        return;
    void *s = ls->get(w);
    if (!s)
        return;
    // Its output: the primary monitor, named to LayerShellQt (6.6: an
    // explicit screen, not the active one, which follows the main window:
    // live on KDE Plasma 2026-12-12); before 6.6, the QWindow's screen
    // (ScreenFromQWindow, 0), set before the surface first maps.
    // (Logged when the output it picks changes.)
    static QString last;
    const QString picked = QStringLiteral("%1 (%2; LayerShellQt 6.6 calls: %3)")
                                   .arg(primary ? primary->name() : QStringLiteral("none"), rule,
                                        ls->setScreen && ls->setWantsToBeOnActiveScreen ? QStringLiteral("yes")
                                                                                        : QStringLiteral("no"));
    if (picked != last) {
        last = picked;
        qInfo("banner output: %s", qPrintable(picked));
    }
    if (ls->setWantsToBeOnActiveScreen)
        ls->setWantsToBeOnActiveScreen(s, false);
    if (ls->setScreen && primary) {
        ls->setScreen(s, primary);
    } else {
        if (primary && !w->isVisible() && w->screen() != primary)
            w->setScreen(primary);
        if (ls->setScreenConfiguration)
            ls->setScreenConfiguration(s, 0);
    }
    // Anchors: top 1, bottom 2, left 4, right 8.
    ls->setAnchors(s, (top ? 1 : 2) | (left ? 4 : 8));
    ls->setMargins(s, QMargins(0, top ? margin : 0, 0, top ? 0 : margin));
}

// Teams' Sharing control bar: centred at the top of the screen (8 px down,
// 5 minimized) or where it was dragged. On Wayland it becomes a layer-shell
// surface above windows (an app can't place its own windows there); on
// X11 the QML window places itself.
extern "C" bool ost_toolbar_prepare(const char *title) noexcept
{
    if (!onGuiThread())
        return false;
    QWindow *w = window_titled(title);
    if (!w || w->isVisible())
        return false;
    w->setProperty("_q_showWithoutActivating", true);
    const LayerShell *ls = layer_shell();
    if (!ls || !QGuiApplication::platformName().startsWith(QLatin1String("wayland")))
        return false;
    void *s = ls->get(w);
    if (!s)
        return false;
    ls->setLayer(s, 3);                 // LayerOverlay: over full-screen windows too
    ls->setKeyboardInteractivity(s, 2); // OnDemand: its menus' search takes keys when clicked
    ls->setActivateOnShow(s, false);
    ls->setScope(s, QStringLiteral("ost-sharing-control-bar"));
    ls->setAnchors(s, 1); // top, centred
    return true;
}

// `x` < 0: centred; else that far from the screen's left. `y` from its top.
extern "C" void ost_toolbar_place(const char *title, int x, int y) noexcept
{
    if (!onGuiThread())
        return;
    QWindow *w = window_titled(title);
    const LayerShell *ls = layer_shell();
    if (!w || !ls || !QGuiApplication::platformName().startsWith(QLatin1String("wayland")))
        return;
    void *s = ls->get(w);
    if (!s)
        return;
    ls->setAnchors(s, x < 0 ? 1 : (1 | 4));
    ls->setMargins(s, QMargins(x < 0 ? 0 : x, y, 0, 0));
}

#include <QtQuick/QQuickItem>
#include <QtQuick/QQuickWindow>

// WindowTool (src/window_tool.rs): the window a QML item is in.
namespace {
QWindow *item_window(void *item)
{
    auto *it = static_cast<QQuickItem *>(item);
    return it ? it->window() : nullptr;
}
} // namespace

// Whether the desktop shows the item's window. On Wayland this is the only
// sign of a minimize (see window_tool.rs): Qt stops treating the window as
// exposed when the compositor suspends it or stops its frame callbacks.
extern "C" bool ost_item_window_exposed(void *item) noexcept
{
    if (!onGuiThread())
        return false;
    QWindow *w = item_window(item);
    return w && w->isVisible() && w->isExposed();
}

// Before the item's window first shows: a layer-shell surface on `layer`
// (2 top, 3 overlay) that takes the keyboard only when clicked and doesn't
// take focus when it appears. False without a layer shell (X11, GNOME):
// the window is left as it is.
extern "C" bool ost_item_layer_prepare(void *item, const char *scope, int layer) noexcept
{
    if (!onGuiThread())
        return false;
    QWindow *w = item_window(item);
    if (!w || w->isVisible())
        return false;
    if (!QGuiApplication::platformName().startsWith(QLatin1String("wayland")) || gnome_family())
        return false;
    const LayerShell *ls = layer_shell();
    if (!ls)
        return false;
    void *s = ls->get(w);
    if (!s)
        return false;
    ls->setLayer(s, layer == 3 ? 3 : 2);
    ls->setKeyboardInteractivity(s, 2); // KeyboardInteractivityOnDemand
    ls->setActivateOnShow(s, false);
    ls->setScope(s, QString::fromUtf8(scope ? scope : "ost"));
    w->setProperty("_ost_layer", true);
    return true;
}

// Anchor the item's layer-shell window: `anchors` top 1, bottom 2, left 4,
// right 8; the margins from those edges of the work area.
extern "C" void ost_item_layer_place(void *item, int anchors, int left, int top, int right, int bottom) noexcept
{
    if (!onGuiThread())
        return;
    QWindow *w = item_window(item);
    const LayerShell *ls = layer_shell();
    if (!w || !ls || !w->property("_ost_layer").toBool())
        return;
    void *s = ls->get(w);
    if (!s)
        return;
    ls->setAnchors(s, anchors);
    ls->setMargins(s, QMargins(left, top, right, bottom));
}

// An overlay surface over a given place: exclusive zone -1 (against the
// output's edges, ignoring panels) and the QWindow's screen as its output
// (LayerShellQt's ScreenFromQWindow, 0), where LayerShellQt has them.
extern "C" void ost_item_layer_overlay(void *item) noexcept
{
    if (!onGuiThread())
        return;
    QWindow *w = item_window(item);
    const LayerShell *ls = layer_shell();
    if (!w || !ls || !w->property("_ost_layer").toBool())
        return;
    void *s = ls->get(w);
    if (!s)
        return;
    if (ls->setExclusiveZone)
        ls->setExclusiveZone(s, -1);
    if (ls->setScreenConfiguration)
        ls->setScreenConfiguration(s, 0);
}

#include <QtGui/QRegion>

// Annotate's window (Teams' annotation entity: transparent, frameless,
// always on top, the whole screen): on Wayland a layer-shell surface on
// the overlay layer anchored to every edge, which takes the keyboard only
// when clicked.
extern "C" bool ost_overlay_prepare(const char *title) noexcept
{
    if (!onGuiThread())
        return false;
    QWindow *w = window_titled(title);
    if (!w || w->isVisible())
        return false;
    w->setProperty("_q_showWithoutActivating", true);
    const LayerShell *ls = layer_shell();
    if (!ls || !QGuiApplication::platformName().startsWith(QLatin1String("wayland")))
        return false;
    void *s = ls->get(w);
    if (!s)
        return false;
    ls->setLayer(s, 3);                 // LayerOverlay
    ls->setKeyboardInteractivity(s, 2); // KeyboardInteractivityOnDemand
    ls->setActivateOnShow(s, false);
    ls->setScope(s, QStringLiteral("ost-annotation"));
    ls->setAnchors(s, 1 | 2 | 4 | 8);
    ls->setMargins(s, QMargins());
    return true;
}

// Where the window titled `title` takes the pointer: only (x, y, w, h), or
// everywhere when w or h is 0 (Whiteboard's click-through mode).
extern "C" void ost_window_input_region(const char *title, int x, int y, int w, int h) noexcept
{
    if (!onGuiThread())
        return;
    QWindow *win = window_titled(title);
    if (!win)
        return;
    win->setMask(w > 0 && h > 0 ? QRegion(x, y, w, h) : QRegion());
}

// For development: with OST_QML_DIR set (a checkout's desktop/qml), QML
// files load from there instead of the compiled-in module, so a QML change
// can be tried without rebuilding. Assets and shaders resolve beside them,
// falling back to the compiled-in ones when the checkout has no such file.
//
// Every one of the module's QML files must come from the same place: a
// file loaded from qrc runs its ahead-of-time compiled code against objects
// made from the disk copy (another type with the same name), which crashed
// at startup (TASK-0364/0374). The module's own type loads name its files
// as qrc:///qt/qml/… as well as qrc:/qt/qml/…, so the match is on the
// scheme and path, not the URL's spelling.
#include <QtCore/QDir>
#include <QtCore/QFile>
#include <QtQml/QQmlAbstractUrlInterceptor>
#include <QtQml/QQmlEngine>

namespace {
class QmlDirInterceptor : public QQmlAbstractUrlInterceptor
{
public:
    explicit QmlDirInterceptor(const QString &dir)
        : m_qml(QDir(dir).absolutePath())
        , m_root(QDir(m_qml + QStringLiteral("/..")).absolutePath())
    { }
    QUrl intercept(const QUrl &url, DataType type) override
    {
        static const QString module = QStringLiteral("/qt/qml/com/ost/desktop/");
        if (type == QmlFile || type == JavaScriptFile) {
            if (url.scheme() != QLatin1String("qrc"))
                return url;
            const QString path = url.path();
            if (!path.startsWith(module + QStringLiteral("qml/")))
                return url;
            const QString file = m_qml + QLatin1Char('/') + path.mid(module.size() + 4);
            return QFile::exists(file) ? QUrl::fromLocalFile(file) : url;
        }
        // A file the disk QML names beside it (../assets/…, ../shaders/…)
        // that the checkout doesn't have: the compiled-in one.
        if (type == UrlString && url.isLocalFile()) {
            const QString file = QDir::cleanPath(url.toLocalFile());
            if (file.startsWith(m_root + QLatin1Char('/')) && !file.startsWith(m_qml + QLatin1Char('/'))
                && !QFile::exists(file)) {
                QUrl q;
                q.setScheme(QStringLiteral("qrc"));
                q.setPath(module + file.mid(m_root.size() + 1));
                if (QFile::exists(QLatin1Char(':') + q.path()))
                    return q;
            }
        }
        return url;
    }

private:
    QString m_qml;
    QString m_root;
};
} // namespace

extern "C" void ost_dev_qml_dir(void *engine, const char *dir) noexcept
{
    if (!engine || !dir || !*dir)
        return;
    static_cast<QQmlEngine *>(engine)->addUrlInterceptor(new QmlDirInterceptor(QString::fromUtf8(dir)));
}

// QQmlApplicationEngine's file selector, dropped (TASK-0667). Its URL
// interceptor sends every URL the QML type loader resolves through
// QFileSelector, which looks in the resources for "+<selector>/" variants
// of each file. OST has none, and under Qt 6.12 the lookups were 5% of
// start-up (TASK-0654's profile, on the type loader's thread). Deleting the
// selector removes its interceptor (its destructor does); other
// interceptors (ost_dev_qml_dir's) are kept.
//
// The engine makes its selector on its first load (Qt 6.10 to 6.12), so
// a one-line object is loaded first, and dropped, to have it made.
#include <QtQml/QQmlApplicationEngine>
#include <QtQml/QQmlFileSelector>

extern "C" void ost_drop_file_selector(void *engine) noexcept
{
    if (!engine)
        return;
    auto *e = static_cast<QQmlApplicationEngine *>(engine);
    auto selectors = e->findChildren<QQmlFileSelector *>(Qt::FindDirectChildrenOnly);
    if (selectors.isEmpty()) {
        e->loadData(QByteArrayLiteral("import QtQml\nQtObject {}"));
        const auto made = e->rootObjects();
        for (QObject *o : made)
            delete o;
        selectors = e->findChildren<QQmlFileSelector *>(Qt::FindDirectChildrenOnly);
    }
    const qsizetype before = e->urlInterceptors().size();
    for (QQmlFileSelector *s : selectors)
        delete s;
    if (selectors.isEmpty() || e->urlInterceptors().size() >= before)
        qWarning("QML file selector not removed (%d found); type loading keeps checking for +selector files",
                 int(selectors.size()));
}

// Development (test-harness builds): a crash (SIGSEGV, SIGBUS, SIGFPE,
// SIGILL, SIGABRT) writes the native stack and the QML/JavaScript stack to
// stderr before the process dies as it would have (TASK-0518: two harness
// runs crashed with nothing in their logs and no core). Best effort: the
// JavaScript stack is read from the crashed process (it allocates), after
// the native one is out.
#if defined(__linux__) && defined(__GLIBC__)
#include <QtQml/QJSEngine>
#include <csignal>
#include <cstdio>
#include <execinfo.h>
#include <unistd.h>
extern "C" Q_DECL_IMPORT char *qt_v4StackTraceForEngine(void *executionEngine);
namespace {
void *g_crashEngine = nullptr;
void writeAll(const char *s, size_t n)
{
    while (n > 0) {
        const ssize_t w = ::write(2, s, n);
        if (w <= 0)
            return;
        s += w;
        n -= size_t(w);
    }
}
void crashTrace(int sig)
{
    char head[64];
    const int n = std::snprintf(head, sizeof head, "\nOST crash: signal %d; native stack:\n", sig);
    writeAll(head, n > 0 ? size_t(n) : 0);
    void *frames[64];
    const int depth = ::backtrace(frames, 64);
    ::backtrace_symbols_fd(frames, depth, 2);
    if (g_crashEngine && QThread::isMainThread()) {
        static const char js[] = "QML/JavaScript stack (GUI thread):\n";
        writeAll(js, sizeof js - 1);
        if (char *t = qt_v4StackTraceForEngine(g_crashEngine))
            writeAll(t, std::strlen(t));
        writeAll("\n", 1);
    }
    // (SA_RESETHAND: the signal is raised again with its default action.)
    std::raise(sig);
}
} // namespace
extern "C" void ost_install_crash_trace(void *engine) noexcept
{
    if (engine)
        g_crashEngine = static_cast<QJSEngine *>(engine)->handle();
    struct sigaction sa {};
    sa.sa_handler = crashTrace;
    sigemptyset(&sa.sa_mask);
    sa.sa_flags = SA_RESETHAND | SA_NODEFER;
    for (int s : {SIGSEGV, SIGBUS, SIGFPE, SIGILL, SIGABRT})
        sigaction(s, &sa, nullptr);
}
#else
extern "C" void ost_install_crash_trace(void *) noexcept { }
#endif

// Development (test-harness builds, OST_QML_DEBUG=1): Qt's QML debugging
// services, so qmlprofiler can record where start-up and a chat switch
// spend the GUI thread (TASK-0484): `qmlprofiler -o out.qtd ost-desktop …`
// passes -qmljsdebugger itself. Called before the engine is made.
#include <QtQml/qqmldebug.h>
extern "C" void ost_enable_qml_debugging() noexcept
{
    QQmlDebuggingEnabler::enableDebugging(true);
}

// FluentIcon's pictures ("image://fluent/<name>?c=<colour>&s=<from>,<to>;…"):
// a bundled single-colour Fluent SVG with its #212121 (or currentColor)
// swapped for the wanted colour, then any other colour swaps (a folder's
// colour), drawn here as the item is made. A data: URL would load in the
// background and leave the icon blank for a frame or more (the app bar's
// Chat and Calendar after start), where Teams shows its icons at once.
// Swapping the colour in the SVG text keeps the picture the same on GPU,
// software and offscreen backends.
#include <QtCore/QBuffer>
#include <QtCore/QHash>
#include <QtCore/QMutex>
#include <QtCore/QUrlQuery>
#include <QtQuick/QQuickImageProvider>

namespace {
class FluentIconProvider : public QQuickImageProvider
{
public:
    FluentIconProvider()
        : QQuickImageProvider(QQuickImageProvider::Image)
    { }

    QImage requestImage(const QString &id, QSize *size, const QSize &requestedSize) override
    {
        const qsizetype q = id.indexOf(QLatin1Char('?'));
        const QUrlQuery query(q < 0 ? QString() : id.mid(q + 1));
        QByteArray svg = text(q < 0 ? id : id.left(q));
        if (svg.isEmpty()) {
            if (size)
                *size = QSize();
            return QImage();
        }
        const QByteArray colour = query.queryItemValue(QStringLiteral("c"), QUrl::FullyDecoded).toUtf8();
        if (!colour.isEmpty()) {
            svg.replace("#212121", colour);
            svg.replace("currentColor", colour);
        }
        const QString swaps = query.queryItemValue(QStringLiteral("s"), QUrl::FullyDecoded);
        for (const QString &pair : swaps.split(QLatin1Char(';'), Qt::SkipEmptyParts)) {
            const QStringList p = pair.split(QLatin1Char(','));
            if (p.size() == 2)
                svg.replace(p[0].toUtf8(), p[1].toUtf8());
        }
        QBuffer buffer(&svg);
        buffer.open(QIODevice::ReadOnly);
        QImageReader reader(&buffer, "svg");
        if (requestedSize.width() > 0 && requestedSize.height() > 0)
            reader.setScaledSize(requestedSize);
        const QImage image = reader.read();
        if (size)
            *size = image.size();
        return image;
    }

private:
    // Each icon's SVG text, read from the bundle once.
    QByteArray text(const QString &name)
    {
        QMutexLocker lock(&m_lock);
        const auto it = m_files.constFind(name);
        if (it != m_files.constEnd())
            return *it;
        QFile file(QStringLiteral(":/qt/qml/com/ost/desktop/assets/icons/") + name + QStringLiteral(".svg"));
        const QByteArray t = file.open(QIODevice::ReadOnly) ? file.readAll() : QByteArray();
        if (t.isEmpty())
            qWarning("icon failed: %s", qPrintable(name));
        m_files.insert(name, t);
        return t;
    }

    QMutex m_lock;
    QHash<QString, QByteArray> m_files;
};
} // namespace

extern "C" void ost_add_icon_provider(void *engine) noexcept
{
    if (engine)
        static_cast<QQmlEngine *>(engine)->addImageProvider(QStringLiteral("fluent"), new FluentIconProvider);
}

#include <QtCore/QByteArray>
#include <QtCore/QString>
#include <QtCore/qlogging.h>

// Qt's and QML's own messages (console.log/warn, Qt warnings) as Qt formats
// them ("qml: …"), handed to OST's log sink (main.rs), which takes the
// credentials out before they reach stderr, as its own logs do.
extern "C" void ost_qt_message(int type, const char *text, size_t len) noexcept;

static void ostQtMessageHandler(QtMsgType type, const QMessageLogContext &context, const QString &message)
{
    const QByteArray line = qFormatLogMessage(type, context, message).toUtf8();
    ost_qt_message(static_cast<int>(type), line.constData(), static_cast<size_t>(line.size()));
}

extern "C" void ost_install_qt_message_handler() noexcept
{
    qInstallMessageHandler(ostQtMessageHandler);
}

#include <QtCore/QElapsedTimer>
#include <QtGui/QKeyEvent>
#include <atomic>
#include <cstdint>

// When the user last used OST: a key, a click, a turn of the wheel, a
// touch, the pointer moving over one of its windows. The working set goes
// back to the system once nobody has for a while (mem_trim.rs, TASK-0492).
// (main.rs: Ctrl went down while watched.)
extern "C" void ost_ctrl_pressed() noexcept;

namespace {
QElapsedTimer &inputClock()
{
    static QElapsedTimer clock;
    return clock;
}
std::atomic<qint64> lastInputMs {0};
// Ctrl going down, reported once (ost_watch_ctrl): Ctrl+1 … 9 may be
// about to open a web app pinned there (TASK-0492).
std::atomic<bool> ctrlWatch {false};

class InputWatch : public QObject
{
public:
    bool eventFilter(QObject *, QEvent *event) override
    {
        if (event->type() == QEvent::KeyPress && ctrlWatch.load(std::memory_order_relaxed)) {
            const auto *key = static_cast<QKeyEvent *>(event);
            if (key->key() == Qt::Key_Control && !key->isAutoRepeat() && ctrlWatch.exchange(false))
                ost_ctrl_pressed();
        }
        switch (event->type()) {
        case QEvent::KeyPress:
        case QEvent::MouseButtonPress:
        case QEvent::MouseMove:
        case QEvent::Wheel:
        case QEvent::TouchBegin:
        case QEvent::TabletPress:
            lastInputMs.store(inputClock().elapsed(), std::memory_order_relaxed);
            break;
        default:
            break;
        }
        return false;
    }
};
} // namespace

// Report Ctrl's next press (once) to ost_ctrl_pressed, or stop.
extern "C" void ost_watch_ctrl(bool on) noexcept
{
    ctrlWatch.store(on, std::memory_order_relaxed);
}

// Start watching (once, on the GUI thread, with the application made).
extern "C" void ost_install_input_watch() noexcept
{
    QCoreApplication *app = QCoreApplication::instance();
    if (!app || !onGuiThread() || inputClock().isValid())
        return;
    inputClock().start();
    static InputWatch watch;
    app->installEventFilter(&watch);
}

// Milliseconds since the last input (since the watch started when there
// was none yet), or -1 before it started. Any thread.
extern "C" std::int64_t ost_ms_since_input() noexcept
{
    // (isValid() is set once, on the GUI thread, before any trim asks.)
    if (!inputClock().isValid())
        return -1;
    return inputClock().elapsed() - lastInputMs.load(std::memory_order_relaxed);
}
