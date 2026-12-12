// desktop/packaging/install-user.sh: outside /usr the menu entry starts the
// installed binary by its full path, quoted as the Desktop Entry
// Specification has it, so GLib lists it when the desktop session's PATH
// lacks the prefix's bin folder (GitHub #288). Real installs into temporary
// prefixes with a stand-in binary, checked with desktop-file-validate and
// GIO's app list and launch where those are installed (CI installs them and
// sets OST_REQUIRE_DESKTOP_TOOLS=1 so they can't be skipped there).
// `node --test desktop/tests/`.
import { test } from "node:test";
import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { mkdtempSync, mkdirSync, writeFileSync, readFileSync, existsSync, rmSync, chmodSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, dirname } from "node:path";
import { fileURLToPath } from "node:url";

const packaging = join(dirname(fileURLToPath(import.meta.url)), "../packaging");
const script = join(packaging, "install-user.sh");
const ID = "io.github.RandyNorthrup.ost.desktop";
const requireTools = process.env.OST_REQUIRE_DESKTOP_TOOLS === "1";
// The issue's graphical-session PATH: no ~/.local/bin, no $PREFIX/bin.
const SESSION_PATH = "/usr/local/sbin:/usr/local/bin:/usr/bin:/bin";

const have = (cmd, args) => spawnSync(cmd, args, { encoding: "utf8" }).status === 0;
const hasValidate = have("desktop-file-validate", ["--help"]);
const hasGio = have("python3", ["-c", "import gi; gi.require_version('Gio', '2.0'); from gi.repository import Gio"]);

function work() {
    const w = mkdtempSync(join(tmpdir(), "ost-install-"));
    // Writes its own path and first argument to $MARK, as a launch check.
    const bin = join(w, "stand-in");
    writeFileSync(bin, '#!/bin/sh\nprintf "%s|%s\\n" "$0" "$1" > "$MARK"\n');
    chmodSync(bin, 0o755);
    mkdirSync(join(w, "empty"));
    return { w, bin };
}

function install(bin, env, cwd) {
    const r = spawnSync("sh", [script, bin], { encoding: "utf8", cwd, env: { PATH: SESSION_PATH, ...env } });
    assert.equal(r.status, 0, r.stdout + r.stderr);
    return r;
}

// The Exec key's first argument read back as the specification has it: the
// value unescaped as a string (`\\` is `\`, `\s` a space), then the quoted
// argument (inside quotes `\x` is x).
function execBinary(entry) {
    const raw = entry.split("\n").find((l) => l.startsWith("Exec="))?.slice(5) ?? "";
    const value = raw.replace(/\\(.)/g, (_, c) => ({ s: " ", n: "\n", t: "\t", r: "\r", "\\": "\\" })[c] ?? "\\" + c);
    if (!value.startsWith('"')) return { bin: value.split(" ")[0], rest: value.slice(value.indexOf(" ")) };
    let bin = "", i = 1;
    for (; i < value.length && value[i] !== '"'; i++) bin += value[i] === "\\" ? value[++i] : value[i];
    return { bin, rest: value.slice(i + 1) };
}

function validate(file) {
    if (!hasValidate) {
        assert.ok(!requireTools, "desktop-file-validate is not installed");
        return;
    }
    const r = spawnSync("desktop-file-validate", [file], { encoding: "utf8" });
    assert.equal(r.status, 0, r.stdout + r.stderr);
    assert.equal(r.stdout + r.stderr, "", "desktop-file-validate warnings");
}

// GIO with only `dataHome`'s entries and the session PATH: whether it lists
// OST, and what a launch with a Teams link started.
function gio(w, dataHome) {
    if (!hasGio) {
        assert.ok(!requireTools, "python3-gi (Gio) is not installed");
        return null;
    }
    const mark = join(w, "mark");
    const r = spawnSync("python3", ["-c", `
import gi; gi.require_version('Gio', '2.0'); from gi.repository import Gio
ids = [a.get_id() for a in Gio.AppInfo.get_all() if 'ost' in (a.get_id() or '').lower()]
print(repr(ids))
if ids: Gio.DesktopAppInfo.new(ids[0]).launch_uris(['msteams:/l/chat/0/0'], None)
`], { encoding: "utf8", env: { PATH: SESSION_PATH, HOME: join(w, "nohome"), XDG_DATA_HOME: dataHome,
        XDG_DATA_DIRS: join(w, "empty"), MARK: mark, PYTHONWARNINGS: "ignore" } });
    assert.equal(r.status, 0, r.stdout + r.stderr);
    let launched = null;
    for (let i = 0; i < 50 && launched === null; i++) {
        if (existsSync(mark)) launched = readFileSync(mark, "utf8").trim();
        else spawnSync("sleep", ["0.1"]);
    }
    return { listed: r.stdout.trim(), launched };
}

test("the default ~/.local install starts the binary by its full path, with a space in it", () => {
    const { w, bin } = work();
    try {
        const home = join(w, "home with space");
        install(bin, { HOME: home });
        const installed = join(home, ".local/bin/ost-desktop");
        const file = join(home, ".local/share/applications", ID);
        const entry = readFileSync(file, "utf8");
        assert.ok(entry.includes(`\nExec="${installed}" %u\n`), entry);
        assert.deepEqual(execBinary(entry), { bin: installed, rest: " %u" });
        // Everything else as packaged (the jump list actions' Exec lines
        // start the same binary).
        const packaged = readFileSync(join(packaging, ID), "utf8");
        assert.equal(entry.split(`Exec="${installed}"`).join("Exec=ost-desktop"), packaged);
        assert.ok(entry.includes(`\nExec="${installed}" msteams:/l/meeting/new\n`), entry);
        validate(file);
        const g = gio(w, join(home, ".local/share"));
        if (g) {
            assert.equal(g.listed, `['${ID}']`);
            assert.equal(g.launched, `${installed}|msteams:/l/chat/0/0`);
        }
    } finally {
        rmSync(w, { recursive: true, force: true });
    }
});

test("a PREFIX with the characters Exec reserves is quoted and escaped", () => {
    const { w, bin } = work();
    try {
        const prefix = join(w, 'opt/a "q" $x `y` b\\z\'s');
        install(bin, { HOME: join(w, "home"), PREFIX: prefix + "/" });
        const installed = join(prefix, "bin/ost-desktop");
        assert.ok(existsSync(installed));
        const file = join(prefix, "share/applications", ID);
        const entry = readFileSync(file, "utf8");
        assert.ok(entry.includes('a \\\\"q\\\\" \\\\$x \\\\`y\\\\` b\\\\\\\\z\'s/bin/ost-desktop" %u\n'), entry);
        assert.deepEqual(execBinary(entry), { bin: installed, rest: " %u" });
        validate(file);
        const g = gio(w, join(prefix, "share"));
        if (g) {
            assert.equal(g.listed, `['${ID}']`);
            assert.equal(g.launched, `${installed}|msteams:/l/chat/0/0`);
        }
    } finally {
        rmSync(w, { recursive: true, force: true });
    }
});

test("a relative PREFIX is written as an absolute path", () => {
    const { w, bin } = work();
    try {
        install(bin, { HOME: join(w, "home"), PREFIX: "rel dir" }, w);
        const entry = readFileSync(join(w, "rel dir/share/applications", ID), "utf8");
        assert.equal(execBinary(entry).bin, join(w, "rel dir/bin/ost-desktop"));
    } finally {
        rmSync(w, { recursive: true, force: true });
    }
});

test("PREFIX=/usr (system packages, staged with DESTDIR) keeps the packaged entry", () => {
    const { w, bin } = work();
    try {
        for (const prefix of ["/usr", "/usr/"]) {
            const stage = join(w, "stage");
            install(bin, { HOME: join(w, "home"), PREFIX: prefix, DESTDIR: stage });
            assert.ok(existsSync(join(stage, "usr/bin/ost-desktop")));
            const file = join(stage, "usr/share/applications", ID);
            assert.equal(readFileSync(file, "utf8"), readFileSync(join(packaging, ID), "utf8"));
            validate(file);
            rmSync(stage, { recursive: true, force: true });
        }
    } finally {
        rmSync(w, { recursive: true, force: true });
    }
});

test("a path an entry can't hold keeps the bare command, with a warning", () => {
    const { w, bin } = work();
    try {
        const prefix = join(w, "100%");
        const r = install(bin, { HOME: join(w, "home"), PREFIX: prefix });
        assert.match(r.stderr, /can't be written into a desktop entry/);
        const entry = readFileSync(join(prefix, "share/applications", ID), "utf8");
        assert.ok(entry.includes("\nExec=ost-desktop %u\n"), entry);
        assert.ok(existsSync(join(prefix, "bin/ost-desktop")));
    } finally {
        rmSync(w, { recursive: true, force: true });
    }
});
