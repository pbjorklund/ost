// OST's VEX (docs/security/vex): the committed OpenVEX document and its
// triage are well formed, tools/vex/build-vex.mjs's triage helpers decide as
// documented, and the release's copy (desktop/packaging/vex-release.mjs)
// keeps only the statements on the libraries a release bundles.
import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { chromiumReason, cmpDotted, sourcePackages, statement, ubuntuFix, upstreamComponents, vulnName } from "../../tools/vex/build-vex.mjs";
import { decide, fixCommits, fixedInBranch, namedFiles, securityPageCommits } from "../../tools/vex/ffmpeg-triage.mjs";
import { releaseVex } from "../packaging/vex-release.mjs";

const root = new URL("../../", import.meta.url);
const vex = JSON.parse(readFileSync(new URL("docs/security/vex/ost.openvex.json", root), "utf8"));
const triage = JSON.parse(readFileSync(new URL("docs/security/vex/triage.json", root), "utf8"));
const STATUSES = ["not_affected", "affected", "fixed", "under_investigation"];
const JUSTIFICATIONS = [
  "component_not_present",
  "vulnerable_code_not_present",
  "vulnerable_code_not_in_execute_path",
  "vulnerable_code_cannot_be_controlled_by_adversary",
  "inline_mitigations_already_exist",
];

// OpenVEX 0.2.0's rules for each status.
function checkReason(where, r) {
  assert.ok(STATUSES.includes(r.status), `${where}: status ${r.status}`);
  if (r.status === "not_affected") {
    assert.ok(JUSTIFICATIONS.includes(r.justification), `${where}: justification ${r.justification}`);
    assert.ok(r.impact?.length > 20 || r.impact_statement?.length > 20, `${where}: not_affected needs its evidence`);
  } else {
    assert.equal(r.justification, undefined, `${where}: a justification only goes with not_affected`);
  }
  if (r.status === "affected") assert.ok(r.action?.length || r.action_statement?.length, `${where}: affected needs an action`);
}

test("the VEX document is OpenVEX 0.2.0 and every statement follows its status rules", () => {
  assert.equal(vex["@context"], "https://openvex.dev/ns/v0.2.0");
  assert.match(vex["@id"], /^https:\/\//);
  assert.ok(vex.author && vex.timestamp && vex.version >= 1);
  assert.ok(vex.statements.length > 400);
  const seen = new Map();
  for (const s of vex.statements) {
    const name = s.vulnerability.name;
    assert.match(name, /^(CVE-\d{4}-\d+|USN-\d+-\d+)$/);
    checkReason(name, s);
    assert.equal(s.products.length, 1);
    const p = s.products[0];
    assert.match(p["@id"], /^pkg:github\/RandyNorthrup\/ost@v\d+\.\d+\.\d+/);
    assert.ok(p.subcomponents.length, `${name}: names the bundled library`);
    for (const c of p.subcomponents) {
      assert.match(
        c["@id"],
        /^pkg:(deb\/ubuntu\/[^@]+@[^?]+\?distro=ubuntu-26\.04|generic\/qt\/qtwebengine@\d+\.\d+\.\d+\?|generic\/[a-z0-9]+@[^?]+\?download_url=https%3A%2F%2F[^&]+&checksum=sha256:[0-9a-f]{64}$)/,
        `${name}: ${c["@id"]}`,
      );
      // One status per vulnerability (by its name or any alias: scanners
      // apply a statement to every alias) and library.
      for (const id of [name, ...(s.vulnerability.aliases || [])]) {
        const key = `${id} ${c["@id"]}`;
        assert.ok(!seen.has(key) || seen.get(key) === s.status, `${key}: two statuses`);
        seen.set(key, s.status);
      }
    }
  }
});

test("every triage decision names a reason, and every reason follows OpenVEX's rules", () => {
  for (const [k, r] of Object.entries({ ...triage.reasons, ...triage.chromium.reasons })) checkReason(k, r);
  for (const [pkg, p] of Object.entries(triage.packages)) {
    const decisions = [...Object.values(p.ids || {}), ...(p.default ? [p.default] : [])];
    for (const d of decisions) {
      const reason = typeof d === "string" ? d : d.reason;
      assert.ok(triage.reasons[reason], `${pkg}: no reason ${reason}`);
    }
  }
  for (const level of Object.values(triage.chromium.levels)) assert.match(level, /^\d+\.\d+\.\d+\.\d+$/);
  for (const [name, u] of Object.entries(triage.upstream || {})) {
    for (const [id, d] of Object.entries(u.ids || {})) {
      const reason = typeof d === "string" ? d : d.reason;
      assert.ok(triage.reasons[reason], `upstream ${name} ${id}: no reason ${reason}`);
    }
  }
});

test("Chrome CVEs are triaged by the platform and component their description names", () => {
  const c = triage.chromium;
  const d = (s) => `${s} (Chromium security severity: High)`;
  assert.equal(chromiumReason(d("Use after free in V8 in Google Chrome prior to 150.0.1.2 allowed a remote attacker ..."), c), "chromium-affected");
  assert.equal(chromiumReason(d("Use after free in Passwords in Google Chrome on Windows prior to 148.0.7778.216 allowed ..."), c), "chromium-other-platform");
  assert.equal(chromiumReason(d("Heap overflow in GPU in Google Chrome on Linux and ChromeOS prior to 148.0.1.1 allowed ..."), c), "chromium-affected");
  assert.equal(chromiumReason(d("Use after free in Omnibox in Google Chrome prior to 150.0.1.2 allowed ..."), c), "chromium-not-built");
  assert.equal(chromiumReason(d("Inappropriate implementation in Extensions in Google Chrome prior to 150.0.1.2 allowed an attacker who convinced a user to install a malicious extension to ..."), c), "chromium-extension");
  assert.equal(chromiumReason(d("Use after free in DevTools in Google Chrome prior to 150.0.1.2 allowed ..."), c), "chromium-devtools");
  assert.ok(cmpDotted("148.0.7778.216", "144.0.7559.96") > 0);
  assert.ok(cmpDotted("144.0.7559.9", "144.0.7559.96") < 0);
  assert.equal(cmpDotted("155.0.8059.85", "155.0.8059.85"), 0);
});

test("OSV records become statements with Ubuntu's fix in the action", () => {
  assert.deepEqual(vulnName({ id: "UBUNTU-CVE-2026-1" }), { name: "CVE-2026-1", aliases: ["UBUNTU-CVE-2026-1"] });
  // A USN's CVEs have statements of their own: not aliases.
  assert.deepEqual(vulnName({ id: "USN-9-1", upstream: ["CVE-2026-1", "CVE-2026-2", "UBUNTU-CVE-2026-1"] }), {
    name: "USN-9-1",
    aliases: [],
    description: "Ubuntu security notice covering CVE-2026-1, CVE-2026-2",
  });
  assert.deepEqual(statement(vulnName({ id: "USN-9-1" }), ["x"], triage.reasons["qt-fixed"]).vulnerability, { name: "USN-9-1" });
  const rec = (eco, fixed) => ({ affected: [{ package: { name: "ffmpeg", ecosystem: eco }, ranges: [{ events: [{ introduced: "0" }, ...(fixed ? [{ fixed }] : [])] }] }] });
  assert.match(ubuntuFix(rec("Ubuntu:Pro:26.04:LTS", "7:8.0.1-3ubuntu2+esm1"), "ffmpeg"), /only in Ubuntu Pro \(ESM Apps\), 7:8\.0\.1-3ubuntu2\+esm1/);
  assert.match(ubuntuFix(rec("Ubuntu:26.04:LTS", "1.2.2-4ubuntu0.26.04.2"), "ffmpeg"), /^Fixed in Ubuntu 1\.2\.2-4ubuntu0\.26\.04\.2; the next release bundles it/);
  assert.equal(ubuntuFix(rec("Ubuntu:26.04:LTS"), "ffmpeg"), "No fixed Ubuntu 26.04 package yet.");
  assert.equal(ubuntuFix(rec("Ubuntu:24.04:LTS", "1"), "ffmpeg"), "No fixed Ubuntu 26.04 package yet.");
  // A public fix wins over a Pro-only one listed before it.
  const both = { affected: [...rec("Ubuntu:Pro:26.04:LTS", "1+esm1").affected, ...rec("Ubuntu:26.04:LTS", "1ubuntu0.1").affected] };
  assert.match(ubuntuFix(both, "ffmpeg"), /^Fixed in Ubuntu 1ubuntu0\.1;/);
  const na = statement({ name: "CVE-1", aliases: [] }, ["pkg:deb/ubuntu/a@1?distro=ubuntu-26.04"], triage.reasons["libsndfile-not-loaded"]);
  assert.equal(na.justification, "vulnerable_code_not_in_execute_path");
  assert.match(na.impact_statement, /nothing loads it/);
  assert.equal(na.action_statement, undefined);
  const a = statement({ name: "CVE-2", aliases: [] }, ["x"], triage.reasons["ffmpeg-reachable"], { fix: "No fixed Ubuntu 26.04 package yet." });
  assert.match(a.action_statement, /^No fixed Ubuntu 26\.04 package yet\. TASK-0655 /);
  const sbom = { components: [
    { name: "libavcodec62", purl: "pkg:deb/ubuntu/libavcodec62@1", properties: [{ name: "ost:source-package", value: "ffmpeg" }, { name: "ost:source-version", value: "1" }] },
    { name: "runtime", properties: [] },
  ] };
  assert.deepEqual([...sourcePackages(sbom).values()], [{ name: "ffmpeg", version: "1", binaries: [{ name: "libavcodec62", purl: "pkg:deb/ubuntu/libavcodec62@1" }] }]);
});

test("a release's VEX keeps the statements on the libraries it bundles, about its version", () => {
  const product = (subs) => [{ "@id": "pkg:github/RandyNorthrup/ost@v0.5.0", subcomponents: subs.map((id) => ({ "@id": id })) }];
  const doc = {
    "@context": "https://openvex.dev/ns/v0.2.0",
    "@id": "x",
    statements: [
      { vulnerability: { name: "CVE-1" }, products: product(["pkg:deb/ubuntu/a@1", "pkg:deb/ubuntu/b@1"]), status: "affected", action_statement: "a" },
      { vulnerability: { name: "CVE-2" }, products: product(["pkg:deb/ubuntu/a@0"]), status: "fixed" },
      { vulnerability: { name: "CVE-3" }, products: product(["pkg:generic/qt/qtwebengine@6.11.3?d=x"]), status: "affected", action_statement: "a" },
      { vulnerability: { name: "CVE-4" }, products: product(["pkg:deb/ubuntu/w@0", "pkg:generic/qt/qtwebengine@6.11.3?d=x"]), status: "affected", action_statement: "a" },
      { vulnerability: { name: "CVE-5" }, products: product(["pkg:generic/ffmpeg@8.1.3?d=x"]), status: "affected", action_statement: "a" },
      { vulnerability: { name: "CVE-6" }, products: product(["pkg:generic/ffmpeg@8.1.4?d=x"]), status: "fixed" },
    ],
  };
  const sbom = { components: [{ purl: "pkg:deb/ubuntu/a@1" }, { purl: "pkg:generic/ffmpeg@8.1.4?d=x" }, { name: "runtime" }] };
  const { doc: out, dropped, matched } = releaseVex(doc, sbom, "0.6.0", { epochSeconds: 0 });
  // CVE-1 lost b@1, CVE-2 a@0, CVE-4 w@0 (it stays for the Flatpak) and
  // CVE-5 the FFmpeg the release doesn't bundle (an upstream build is
  // matched by its exact version, unlike the Flatpak's QtWebEngine).
  assert.equal(dropped, 4);
  assert.equal(matched, 2);
  assert.deepEqual(out.statements.map((s) => s.vulnerability.name), ["CVE-1", "CVE-3", "CVE-4", "CVE-6"]);
  assert.deepEqual(out.statements[2].products[0].subcomponents, [{ "@id": "pkg:generic/qt/qtwebengine@6.11.3?d=x" }]);
  // The Flatpak's statements alone don't match a release.
  assert.equal(releaseVex(doc, { components: [] }, "0.6.0").matched, 0);
  assert.deepEqual(out.statements[0].products, [{ "@id": "pkg:github/RandyNorthrup/ost@v0.6.0", subcomponents: [{ "@id": "pkg:deb/ubuntu/a@1" }] }]);
  assert.equal(out["@id"], "https://github.com/RandyNorthrup/ost/releases/download/v0.6.0/ost-0.6.0.openvex.json");
  assert.equal(out.timestamp, "1970-01-01T00:00:00Z");
  // The committed VEX matches the release it was triaged against.
  const v = /@v([^\s"]+)$/.exec(vex.statements[0].products[0]["@id"])[1];
  assert.ok(vex.tooling.includes(`OST ${v}'s bundled libraries`));
});

test("the upstream FFmpeg's vulnerabilities are decided from its fix commits and the build's sources", () => {
  const rec = (details, urls = []) => ({ details, references: urls.map((url) => ({ type: "WEB", url })) });
  assert.deepEqual(
    fixCommits(rec("x", [
      "https://github.com/FFmpeg/FFmpeg/commit/0cd2a70eacd510c2efed48b9fc177c7cb2bc549f",
      "https://code.ffmpeg.org/FFmpeg/FFmpeg/commit/57A2E704B4",
      "https://git.ffmpeg.org/gitweb/ffmpeg.git/commit/d377212904a19fc740d721cbda0ba58fa3805a29",
      "https://code.ffmpeg.org/FFmpeg/FFmpeg/pulls/24383",
    ])),
    ["0cd2a70eacd510c2efed48b9fc177c7cb2bc549f", "57a2e704b4", "d377212904a19fc740d721cbda0ba58fa3805a29"],
  );
  // A commit in the text counts only when the text calls it the fix.
  assert.deepEqual(fixCommits(rec("A heap overflow in mov.c, fixed in commit b506faf1.")), ["b506faf1"]);
  assert.deepEqual(fixCommits(rec("FFmpeg commit 1a2b3c4d contains a NULL pointer dereference.")), []);
  assert.deepEqual(fixCommits(rec("A use after free, introduced in commit 1a2b3c4d. It was fixed later.")), []);
  assert.equal(fixedInBranch("FFmpeg before 8.1.3 and 9.x before 9.0.2 has a flaw", "8.1.4"), "8.1.3");
  assert.equal(fixedInBranch("FFmpeg 9.x before 9.0.2", "8.1.4"), undefined);
  const sources = new Set(["libavcodec/h264dec.c", "libavformat/mov.c"]);
  // Code the build doesn't compile: not present, even without the fix.
  assert.equal(
    decide(rec("x"), "8.1.4", [{ sha: "a", inRelease: false, files: ["libavformat/tls_mbedtls.c", "libavformat/tls.h"] }], new Set([...sources, "libavformat/avformat.h"])).reason,
    "ffmpeg-upstream-not-built",
  );
  // Compiled, fixed in the release (directly or cherry-picked).
  const fixed = decide(rec("x"), "8.1.4", [{ sha: "b".repeat(40), inRelease: true, as: "c".repeat(40), files: ["libavformat/mov.c"] }], sources);
  assert.equal(fixed.reason, "ffmpeg-upstream-fixed");
  assert.match(fixed.notes, /bbbbbbbbbb \(as cccccccccc\)/);
  // One of its fixes missing, or a commit the clone doesn't have: not decided.
  assert.equal(decide(rec("x"), "8.1.4", [{ sha: "d", inRelease: true, files: ["libavformat/mov.c"] }, { sha: "e", inRelease: false, files: [] }], sources), undefined);
  assert.equal(decide(rec("x"), "8.1.4", [{ sha: "f", inRelease: undefined, files: [] }], sources), undefined);
  // A record that names the commit it was found at: not a fix, even when linked.
  assert.deepEqual(
    fixCommits(rec("A heap overflow in alphablend.c of FFmpeg git-master commit 722a217e allows a DoS.", ["https://github.com/FFmpeg/FFmpeg/commit/722a217e"])),
    [],
  );
  // A fix to a header the build compiles (an enabled decoder includes it) isn't "not built".
  assert.equal(
    decide(rec("x"), "8.1.4", [{ sha: "a", inRelease: false, files: ["libavcodec/get_bits.h", "libavcodec/unused_dec.c"] }], new Set([...sources, "libavcodec/get_bits.h"])),
    undefined,
  );
  // Not "not built" from one commit's files while another fix commit is unknown.
  assert.equal(
    decide(rec("x"), "8.1.4", [{ sha: "a", inRelease: false, files: ["libavformat/tls_mbedtls.c"] }, { sha: "b", inRelease: undefined, files: [] }], sources),
    undefined,
  );
  // No commits: the record's own versions.
  assert.equal(decide(rec("FFmpeg before 8.1.3"), "8.1.4", [], sources).reason, "ffmpeg-upstream-fixed");
  assert.equal(decide(rec("FFmpeg before 8.1.5"), "8.1.4", [], sources), undefined);
  // No commits, but the text names the file.
  const tree = new Set(["libavcodec/g726.c", "libavcodec/h264dec.c", "libavfilter/af_firequalizer.c"]);
  assert.deepEqual(namedFiles("a flaw in g726_decode_frame() in libavcodec/g726.c", tree), ["libavcodec/g726.c"]);
  assert.deepEqual(namedFiles("in the Firequalizer filter (af_firequalizer.c)", tree), ["libavfilter/af_firequalizer.c"]);
  assert.deepEqual(namedFiles("in gone.c", tree), []);
  assert.equal(decide(rec("NULL deref in libavcodec/g726.c"), "8.1.4", [], sources, tree).reason, "ffmpeg-upstream-not-built");
  assert.equal(decide(rec("overflow in libavcodec/h264dec.c"), "8.1.4", [], sources, tree), undefined);
  assert.deepEqual(fixCommits(rec("FFmpeg through 8.1.2, fixed in commit b506faf, has a flaw")), ["b506faf"]);
  // FFmpeg's security page adds the commits it lists for the CVE.
  const page = securityPageCommits("<li>CVE-2026-30999, 874cd67a3c560fcc2edbfc38940777610670b604 / 144af8f81abc1385631b4e1f4672cd415a9c6e05</li>");
  assert.deepEqual(fixCommits({ id: "UBUNTU-CVE-2026-30999", details: "x" }, page), [
    "874cd67a3c560fcc2edbfc38940777610670b604",
    "144af8f81abc1385631b4e1f4672cd415a9c6e05",
  ]);
  // The command-line tools only.
  assert.equal(decide(rec("x"), "8.1.4", [{ sha: "h", inRelease: false, files: ["fftools/ffmpeg_opt.c", "doc/ffmpeg.texi"] }], sources).reason, "ffmpeg-cli-tool");
  // Only a header changed and the list has no headers (an older build): not known.
  assert.equal(decide(rec("x"), "8.1.4", [{ sha: "g", inRelease: false, files: ["libavcodec/foo.h"] }], sources), undefined);
  // With headers in the list: one no compiled file includes isn't built.
  assert.equal(
    decide(rec("x"), "8.1.4", [{ sha: "g", inRelease: false, files: ["libavcodec/foo.h"] }], new Set([...sources, "libavcodec/get_bits.h"])).reason,
    "ffmpeg-upstream-not-built",
  );
});

test("libraries built from an upstream release are found in the SBOM by their property", () => {
  const sbom = { components: [
    { name: "libx", purl: "pkg:deb/ubuntu/libx@1", properties: [{ name: "ost:source-package", value: "x" }] },
    { name: "ffmpeg", version: "8.1.4", purl: "pkg:generic/ffmpeg@8.1.4?d=x", properties: [{ name: "ost:upstream-component", value: "ffmpeg" }] },
  ] };
  assert.deepEqual(upstreamComponents(sbom), [{ name: "ffmpeg", version: "8.1.4", purl: "pkg:generic/ffmpeg@8.1.4?d=x" }]);
  assert.deepEqual([...sourcePackages(sbom).keys()], ["x"]);
});
