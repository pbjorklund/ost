#!/usr/bin/env node
// Builds docs/security/vex/ost.openvex.json, the OpenVEX statement on the
// known vulnerabilities in the libraries OST's packages bundle
// (docs/security/vex/README.md):
//   - every OSV.dev record for the Ubuntu 26.04 source packages the AppImage,
//     the tarball and AUR ost-bin bundle (a release's
//     ost-<version>-bundled-libraries.cdx.json), triaged by
//     docs/security/vex/triage.json;
//   - every Chromium vulnerability Chrome fixed after the Chromium security
//     level of the bundled QtWebEngine (the AppImage's from the SBOM, the
//     Flatpak's from --flatpak-qtwebengine), from OSV.dev's Debian chromium
//     records, triaged by component and platform.
//
//   node tools/vex/build-vex.mjs --sbom ost-0.5.0-bundled-libraries.cdx.json \
//     --flatpak-qtwebengine 6.11.3 [--cache <dir>] [--out docs/security/vex/ost.openvex.json]
//
// It sends OSV.dev only package names and versions. A vulnerability
// triage.json has no decision for is written as under_investigation and
// listed, and the exit status is then 1: add a decision and run it again.
import { existsSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";

const OSV = "https://api.osv.dev/v1";
const ECOSYSTEM = "Ubuntu:26.04";
const PRODUCT = "pkg:github/RandyNorthrup/ost";
const DOC_ID = "https://github.com/RandyNorthrup/ost/blob/main/docs/security/vex/ost.openvex.json";
const HERE = dirname(fileURLToPath(import.meta.url));
const TRIAGE = join(HERE, "../../docs/security/vex/triage.json");

// Compares dotted version numbers (Chrome's 144.0.7559.96).
export function cmpDotted(a, b) {
  const x = a.split(".").map(Number);
  const y = b.split(".").map(Number);
  for (let i = 0; i < Math.max(x.length, y.length); i++) {
    if ((x[i] || 0) !== (y[i] || 0)) return (x[i] || 0) - (y[i] || 0);
  }
  return 0;
}

// The bundled Ubuntu source packages, each with its version and the purls
// of its bundled binary packages, from a bundled-libraries SBOM.
export function sourcePackages(sbom) {
  const out = new Map();
  for (const c of sbom.components || []) {
    const p = Object.fromEntries((c.properties || []).map((x) => [x.name, x.value]));
    const name = p["ost:source-package"];
    if (!name || !c.purl) continue;
    if (!out.has(name)) out.set(name, { name, version: p["ost:source-version"], binaries: [] });
    out.get(name).binaries.push({ name: c.name, purl: c.purl });
  }
  return out;
}

// The vulnerability's name (its CVE where OSV has one, else OSV's id: a USN)
// and aliases. A USN covers several CVEs, each with a statement of its own,
// so they go in its description, not its aliases (a scanner applies a
// statement to every alias).
export function vulnName(record) {
  const m = /^(?:UBUNTU|DEBIAN)-(CVE-\d+-\d+)$/.exec(record.id);
  if (m) return { name: m[1], aliases: [record.id] };
  const cves = (record.upstream || []).filter((u) => u.startsWith("CVE-"));
  return { name: record.id, aliases: [], ...(cves.length ? { description: `Ubuntu security notice covering ${cves.join(", ")}` } : {}) };
}

// What Ubuntu says about a fix for the source package, for an affected
// statement's action. A fix in the public archive wins over one only in
// Ubuntu Pro, whichever the record lists first.
export function ubuntuFix(record, source) {
  let pro;
  for (const a of record.affected || []) {
    if (a.package?.name !== source || !/(^|:)26\.04(:|$)/.test(a.package?.ecosystem || "")) continue;
    for (const r of a.ranges || []) {
      for (const e of r.events || []) {
        if (!e.fixed) continue;
        if (!a.package.ecosystem.includes("Pro")) {
          return `Fixed in Ubuntu ${e.fixed}; the next release bundles it (each release builds from the current archive).`;
        }
        pro ??= e.fixed;
      }
    }
  }
  if (pro) return `Ubuntu fixes it only in Ubuntu Pro (ESM Apps), ${pro}, which the release (built from the public archive) doesn't get.`;
  return "No fixed Ubuntu 26.04 package yet.";
}

// The OpenVEX statement for a decision (a reason from triage.json, with its
// own notes when the decision has them).
export function statement(vuln, subcomponents, reason, { notes, fix } = {}) {
  const s = {
    vulnerability: {
      name: vuln.name,
      ...(vuln.description ? { description: vuln.description } : {}),
      ...(vuln.aliases.length ? { aliases: vuln.aliases } : {}),
    },
    products: [{ "@id": PRODUCT, subcomponents: subcomponents.map((id) => ({ "@id": id })) }],
    status: reason.status,
  };
  const n = [reason.status_notes, notes].filter(Boolean).join(" ");
  if (reason.status === "not_affected") {
    s.justification = reason.justification;
    s.impact_statement = [reason.impact, notes].filter(Boolean).join(" ");
  } else if (n) {
    s.status_notes = n;
  }
  if (reason.status === "affected") s.action_statement = [fix, reason.action].filter(Boolean).join(" ");
  return s;
}

// Chromium's triage: the platform or component a Chrome CVE's description
// names.
export function chromiumReason(description, chromium) {
  const platform = /Google Chrome on ([A-Za-z ,]+?) prior to/.exec(description);
  if (platform && !/Linux/.test(platform[1])) return "chromium-other-platform";
  if (/Chrome for (iOS|Android)/.test(description)) return "chromium-other-platform";
  const component = / in (.+?) in Google Chrome/.exec(description)?.[1] || "";
  if (chromium.notBuilt.includes(component)) return "chromium-not-built";
  if (/malicious extension|crafted Chrome Extension|install a (malicious|crafted) extension/i.test(description)) return "chromium-extension";
  if (component === "DevTools") return "chromium-devtools";
  return "chromium-affected";
}

export async function cached(cache, key, fetcher) {
  const f = cache && join(cache, `${key.replace(/[^A-Za-z0-9._-]/g, "_")}.json`);
  if (f && existsSync(f)) return JSON.parse(readFileSync(f, "utf8"));
  const v = await fetcher();
  if (f) writeFileSync(f, JSON.stringify(v));
  return v;
}

async function post(path, body) {
  for (let attempt = 0; ; attempt++) {
    const r = await fetch(`${OSV}${path}`, { method: "POST", headers: { "content-type": "application/json" }, body: JSON.stringify(body) });
    if (r.ok) return r.json();
    if (attempt === 3) throw new Error(`OSV ${path}: HTTP ${r.status}`);
    await new Promise((s) => setTimeout(s, 2000 * (attempt + 1)));
  }
}

export async function vulnRecord(cache, id) {
  return cached(cache, id, async () => {
    for (let attempt = 0; ; attempt++) {
      const r = await fetch(`${OSV}/vulns/${encodeURIComponent(id)}`);
      if (r.ok) return r.json();
      if (attempt === 3) throw new Error(`OSV vulns/${id}: HTTP ${r.status}`);
      await new Promise((s) => setTimeout(s, 2000 * (attempt + 1)));
    }
  });
}

// Every OSV id for one package at one version, through all result pages.
export async function query(cache, pkg, ecosystem, version) {
  return cached(cache, `q-${ecosystem}-${pkg}-${version}`, async () => {
    const ids = [];
    let page_token;
    do {
      const j = await post("/query", { package: { name: pkg, ecosystem }, version, page_token });
      for (const v of j.vulns || []) ids.push({ id: v.id, details: v.details || v.summary || "" });
      page_token = j.next_page_token;
    } while (page_token);
    return ids;
  });
}

// One OSV id per known FFmpeg vulnerability, for an FFmpeg built from its
// upstream release (desktop/packaging/build-ffmpeg.sh): every record
// Ubuntu 26.04's tracker has for its ffmpeg (all versions: the CVEs known
// against FFmpeg 8), and every Debian record still open at that upstream
// version; Ubuntu's record where both have one, and not Ubuntu's notices
// (USN), which are about its package.
export async function ffmpegRecordIds(cache, version) {
  const ubuntu = await query(cache, "ffmpeg", ECOSYSTEM, undefined);
  const debian = await query(cache, "ffmpeg", "Debian", `7:${version}-1`);
  const byCve = new Map();
  for (const { id } of [...ubuntu, ...debian]) {
    // Ubuntu's security notices are about its own package (their CVEs each
    // have a record of their own).
    if (id.startsWith("USN-")) continue;
    const key = /(CVE-\d+-\d+)$/.exec(id)?.[1] || id;
    if (!byCve.has(key)) byCve.set(key, id);
  }
  return [...byCve.values()].sort();
}

// The libraries built from an upstream release (the SBOM's
// ost:upstream-component property): name, version and purl.
export function upstreamComponents(sbom) {
  const out = [];
  for (const c of sbom.components || []) {
    const name = (c.properties || []).find((x) => x.name === "ost:upstream-component")?.value;
    if (name && c.purl) out.push({ name, version: c.version, purl: c.purl });
  }
  return out;
}

function args(argv) {
  const a = { out: join(HERE, "../../docs/security/vex/ost.openvex.json") };
  for (let i = 0; i < argv.length; i += 2) a[argv[i].replace(/^--/, "")] = argv[i + 1];
  if (!a.sbom) throw new Error("usage: build-vex.mjs --sbom <bundled-libraries.cdx.json> [--version <version>] [--flatpak-qtwebengine <version>] [--cache <dir>] [--out <file>]");
  return a;
}

// One statement per line: the file stays reviewable in diffs.
export function serialize(doc) {
  const { statements, ...head } = doc;
  const top = JSON.stringify(head, null, 2).replace(/\n}$/, "");
  return `${top},\n  "statements": [\n${statements.map((s) => `    ${JSON.stringify(s)}`).join(",\n")}\n  ]\n}\n`;
}

async function main() {
  const a = args(process.argv.slice(2));
  if (a.cache) mkdirSync(a.cache, { recursive: true });
  const triage = JSON.parse(readFileSync(TRIAGE, "utf8"));
  const sbom = JSON.parse(readFileSync(a.sbom, "utf8"));
  // --version: the version the statements are about (a release dry run's SBOM
  // names its own, <version>-dryrun<n>; the VEX for the next release from
  // main is about <Cargo.toml version>+main).
  const version = a.version || sbom.metadata?.component?.version;
  const sources = sourcePackages(sbom);
  const statements = [];
  const untriaged = [];
  const byDefault = [];

  for (const src of [...sources.values()].sort((x, y) => x.name.localeCompare(y.name))) {
    const hits = await query(a.cache, src.name, ECOSYSTEM, src.version);
    const purls = src.binaries.map((b) => b.purl).sort();
    for (const { id } of hits.sort((x, y) => x.id.localeCompare(y.id))) {
      const record = await vulnRecord(a.cache, id);
      const vuln = vulnName(record);
      const pkg = triage.packages[src.name] || { ids: {} };
      let decision = pkg.ids?.[vuln.name];
      if (!decision && pkg.default) {
        decision = pkg.default;
        byDefault.push(`${src.name} ${vuln.name}`);
      }
      if (!decision) {
        untriaged.push(`${src.name} ${vuln.name}`);
        statements.push(statement(vuln, purls, { status: "under_investigation", status_notes: "Not triaged yet." }));
        continue;
      }
      const { reason, notes } = typeof decision === "string" ? { reason: decision } : decision;
      const r = triage.reasons[reason];
      if (!r) throw new Error(`triage.json: ${src.name} ${vuln.name}: no reason "${reason}"`);
      statements.push(statement(vuln, purls, r, { notes, fix: ubuntuFix(record, src.name) }));
    }
  }

  // Libraries built from an upstream release (FFmpeg, build-ffmpeg.sh),
  // triaged in triage.json's upstream.<name> (tools/vex/ffmpeg-triage.mjs
  // fills in most of it from FFmpeg's git history and the build's sources).
  for (const u of upstreamComponents(sbom)) {
    const t = triage.upstream?.[u.name];
    if (!t) throw new Error(`triage.json: no upstream.${u.name} for the bundled ${u.name} ${u.version}`);
    if (u.name !== "ffmpeg") throw new Error(`build-vex.mjs: no vulnerability source for the upstream ${u.name}`);
    for (const id of await ffmpegRecordIds(a.cache, u.version)) {
      const record = await vulnRecord(a.cache, id);
      const vuln = vulnName(record);
      let decision = t.ids?.[vuln.name];
      // A decision made for other versions (a person's, "versions") needs a
      // new look at this one.
      if (decision?.versions && !decision.versions.includes(u.version)) decision = undefined;
      if (!decision && t.default) {
        decision = t.default;
        byDefault.push(`${u.name}@${u.version} ${vuln.name}`);
      }
      if (!decision) {
        untriaged.push(`${u.name}@${u.version} ${vuln.name}`);
        statements.push(statement(vuln, [u.purl], { status: "under_investigation", status_notes: "Not triaged yet." }));
        continue;
      }
      const { reason, notes } = typeof decision === "string" ? { reason: decision } : decision;
      const r = triage.reasons[reason];
      if (!r) throw new Error(`triage.json: upstream ${u.name} ${vuln.name}: no reason "${reason}"`);
      statements.push(statement(vuln, [u.purl], r, { notes }));
    }
  }

  // Chromium in QtWebEngine: the AppImage's (Ubuntu's qt6-webengine) and the
  // Flatpak's (Flathub's io.qt.qtwebengine.BaseApp).
  const chromium = triage.chromium;
  const webengine = sources.get("qt6-webengine");
  const qtVersion = (v) => /^(\d+\.\d+\.\d+)/.exec(v)?.[1];
  const builds = [];
  if (webengine) {
    const v = qtVersion(webengine.version);
    const purl = (name) => webengine.binaries.find((b) => b.name === name)?.purl;
    builds.push({ qt: v, level: chromium.levels[v], web: [purl("libqt6webenginecore6"), purl("libqt6webenginecore6-bin")].filter(Boolean), pdf: [purl("libqt6pdf6")].filter(Boolean) });
  }
  if (a["flatpak-qtwebengine"]) {
    const v = a["flatpak-qtwebengine"];
    builds.push({ qt: v, level: chromium.levels[v], web: [`pkg:generic/qt/qtwebengine@${v}?distribution=flathub-io.qt.qtwebengine.BaseApp`], pdf: [] });
  }
  for (const b of builds) if (!b.level) throw new Error(`triage.json chromium.levels: no Chromium security level for QtWebEngine ${b.qt}`);
  if (builds.length) {
    const lowest = builds.map((b) => b.level).sort(cmpDotted)[0];
    // Debian's chromium records name the Chrome version that fixed each
    // CVE; the query version only has to be older than every fix we want.
    const records = await query(a.cache, "chromium", "Debian:13", `${lowest}-1~deb13u1`);
    const seen = new Set();
    for (const { id, details } of records) {
      const fixedIn = /prior to (\d+\.\d+\.\d+\.\d+)/.exec(details)?.[1];
      const cve = /^DEBIAN-(CVE-\d+-\d+)$/.exec(id)?.[1];
      if (!fixedIn || !cve || seen.has(cve)) continue;
      const open = builds.filter((b) => cmpDotted(fixedIn, b.level) > 0);
      if (!open.length) continue;
      seen.add(cve);
      const pdf = chromium.pdf.includes(/ in (.+?) in Google Chrome/.exec(details)?.[1]);
      const subs = open.flatMap((b) => [...b.web, ...(pdf ? b.pdf : [])]);
      const reason = chromium.reasons[chromiumReason(details, chromium)];
      statements.push(statement({ name: cve, aliases: [] }, subs, reason, { notes: `Fixed in Chrome ${fixedIn}.` }));
    }
  }

  const doc = {
    "@context": "https://openvex.dev/ns/v0.2.0",
    "@id": DOC_ID,
    author: "OST project <https://github.com/RandyNorthrup/ost>",
    role: "Document Creator",
    timestamp: a.date || new Date().toISOString().replace(/\.\d{3}Z$/, "Z"),
    version: 1,
    tooling: `tools/vex/build-vex.mjs (OSV.dev; triage in docs/security/vex/triage.json), for OST ${version}'s bundled libraries${a["flatpak-qtwebengine"] ? ` and its Flatpak's QtWebEngine ${a["flatpak-qtwebengine"]}` : ""}`,
    statements: statements.map((s) => ({ ...s, products: s.products.map((p) => ({ ...p, "@id": `${PRODUCT}@v${version}` })) })),
  };
  writeFileSync(a.out, serialize(doc));
  const count = {};
  for (const s of doc.statements) count[s.status] = (count[s.status] || 0) + 1;
  console.log(`${a.out}: ${doc.statements.length} statements`, count);
  if (byDefault.length) console.log(`Triaged by a package default (check they fit): ${byDefault.length}\n  ${byDefault.join("\n  ")}`);
  if (untriaged.length) {
    console.error(`Not triaged yet (add them to triage.json): ${untriaged.length}\n  ${untriaged.join("\n  ")}`);
    process.exitCode = 1;
  }
}

if (import.meta.url === pathToFileURL(process.argv[1] || "").href) await main();
