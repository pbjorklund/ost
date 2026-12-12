#!/usr/bin/env node
// Triage evidence for the FFmpeg OST's AppImage bundles (built from an
// upstream release by desktop/packaging/build-ffmpeg.sh, TASK-0655): for
// every known FFmpeg vulnerability (the same records build-vex.mjs reads),
// whether the release OST builds contains the fix, or doesn't compile the
// code it's in at all, from FFmpeg's own git history and the list of
// source files the build compiled.
//
//   node tools/vex/ffmpeg-triage.mjs --repo <FFmpeg git clone> --sources <SOURCES> \
//     [--security-page <saved https://ffmpeg.org/security.html>] [--cache <dir>] [--write]
//
// <SOURCES> is the build's usr/share/doc/ffmpeg/SOURCES (in the AppImage,
// or build-ffmpeg.sh's <prefix>/share/doc/ffmpeg/SOURCES); the version is
// read from the BUILD-INFO beside it, and the release tag (n<version>) from
// the clone (a blobless clone is enough: git clone --filter=blob:none
// https://github.com/FFmpeg/FFmpeg). For each vulnerability:
//   - the fix commits its record links (FFmpeg's GitHub mirror,
//     code.ffmpeg.org, git.ffmpeg.org) or names in its text, and the ones
//     FFmpeg's security page lists for the CVE;
//   - "not built" when every C or assembly file those commits change is
//     one the build doesn't compile (vulnerable_code_not_present);
//   - else "fixed" when every one of them is in the release (an ancestor
//     of its tag, cherry-picked onto its branch ("cherry picked from
//     commit <sha>"), or a commit with the same subject);
//   - else "fixed" when the record says the release's branch fixed it in a
//     point release no newer than OST's ("before 8.1.3");
//   - else it's left for a person to triage, and listed.
// With --write, triage.json's upstream.ffmpeg.ids gets every decision it
// made (each with its evidence and the version it holds for); decisions it
// couldn't make, and ones a person made for this version ("manual": true),
// are kept as they are.
import { execFileSync } from "node:child_process";
import { existsSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
import { cmpDotted, ffmpegRecordIds, vulnName, vulnRecord } from "./build-vex.mjs";

const HERE = dirname(fileURLToPath(import.meta.url));
const TRIAGE = join(HERE, "../../docs/security/vex/triage.json");

// FFmpeg's security page (https://ffmpeg.org/security.html): for each CVE,
// the commits that fixed it ("CVE-2026-8461, <backport> / <master>").
export function securityPageCommits(html) {
  const text = html.replace(/<[^>]+>/g, " ").replace(/&nbsp;/g, " ");
  const out = new Map();
  for (const m of text.matchAll(/(CVE-\d+-\d+),\s*([0-9a-f]{7,40})(?:\s*\/\s*([0-9a-f]{7,40}))?/g)) {
    if (!out.has(m[1])) out.set(m[1], []);
    out.get(m[1]).push([m[2], m[3]].filter(Boolean));
  }
  return out;
}

// The fix commits a record links (and, from FFmpeg's security page, the
// commits it lists for the CVE: `page`, securityPageCommits' map).
export function fixCommits(record, page) {
  const out = new Set();
  const cve = /(CVE-\d+-\d+)$/.exec(record.id || "")?.[1];
  for (const group of (cve && page?.get(cve)) || []) for (const c of group) out.add(c.toLowerCase());
  // Commits the record's text names as where the flaw was found or
  // introduced ("git-master commit 722a217", "introduced in commit ...",
  // "commit ... contains"): never its fix, even when also linked.
  const text = record.details || record.summary || "";
  const notFix = [];
  for (const m of text.matchAll(/\bcommits?\s+([0-9a-f]{7,40})\b/gi)) {
    const clause = text.slice(Math.max(0, m.index - 60), m.index).split(/[.;]\s/).pop();
    const after = text.slice(m.index + m[0].length, m.index + m[0].length + 30);
    if (/\b(introduc|vulnerab|contains|found|master|affected|as of|since|regress)/i.test(clause) || /^\s*(contains|is vulnerable|introduced)/i.test(after))
      notFix.push(m[1].toLowerCase());
  }
  const named = (sha) => notFix.some((n) => n.startsWith(sha) || sha.startsWith(n));
  for (const r of record.references || []) {
    const u = r.url || "";
    const m =
      /(?:github\.com\/FFmpeg\/FFmpeg|code\.ffmpeg\.org\/FFmpeg\/FFmpeg)\/commit\/([0-9a-f]{7,40})/i.exec(u) ||
      /git\.(?:videolan\.org|ffmpeg\.org)\/.*[;?&](?:h|a=commit;h)=([0-9a-f]{7,40})/i.exec(u) ||
      /git\.ffmpeg\.org\/gitweb\/ffmpeg\.git\/commit\/([0-9a-f]{7,40})/i.exec(u);
    if (m && !named(m[1].toLowerCase())) out.add(m[1].toLowerCase());
  }
  // "... fixed in commit b506faf ..." in the record's own text: only a
  // commit the text calls the fix ("introduced in commit ...", or a
  // record that names the vulnerable commit, says nothing about a fix).
  for (const m of text.matchAll(/\bcommits?\s+([0-9a-f]{7,40})\b/gi)) {
    const before = text.slice(Math.max(0, m.index - 60), m.index);
    const clause = before.split(/[.;]\s/).pop();
    if (/\b(fix(e[sd])?|patch(e[sd])?|resolv(e[sd])?|addressed|before|prior to)\b/i.test(clause) && !/\b(introduc|vulnerab|contains)/i.test(clause))
      out.add(m[1].toLowerCase());
  }
  return [...out];
}

// The FFmpeg source files a record's text names ("libavcodec/g726.c",
// "af_firequalizer.c"), resolved against the release's tree (a bare name
// to every path with that name), or [] when it names none or one the
// tree doesn't have (then nothing is concluded from the text).
export function namedFiles(details, treeFiles) {
  const names = [...new Set([...(details || "").matchAll(/\b((?:lib[a-z]+\/)?(?:[a-z0-9_]+\/)*[a-z0-9_]+\.(?:c|S|asm|h))\b/gi)].map((m) => m[1]))];
  const out = [];
  for (const n of names) {
    const hits = n.includes("/") ? (treeFiles.has(n) ? [n] : []) : [...treeFiles].filter((f) => f.endsWith(`/${n}`));
    if (!hits.length) return [];
    out.push(...hits);
  }
  return out;
}

// The point release of OST's branch (major.minor of `version`) that the
// record's text says fixed it ("FFmpeg before 8.1.3 and 9.x before 9.0.2"),
// or undefined.
export function fixedInBranch(details, version) {
  const branch = version.split(".").slice(0, 2).join(".");
  for (const m of (details || "").matchAll(/\b(?:before|prior to)\s+(?:version\s+)?(\d+\.\d+(?:\.\d+)?)/gi)) {
    const v = m[1];
    if (v.split(".").slice(0, 2).join(".") === branch) return v;
  }
  return undefined;
}

// The decision for one record, given facts about its fix commits.
//   commits: [{ sha, inRelease, as, files }] (files: the paths it changed)
//   sources: Set of compiled source paths
//   treeFiles: Set of the release's source paths (for files the text names)
export function decide(record, version, commits, sources, treeFiles = new Set()) {
  // Sources and headers. SOURCES lists the headers the compiled files
  // include too (from their dependency files), so a fix to a header an
  // enabled decoder includes keeps the record from reading as not built.
  // With a list that has no headers (an older build), a fix that changes
  // one is never "not built".
  const header = (f) => /^lib[a-z]+\/.*\.h$/.test(f);
  const knowsHeaders = [...sources].some(header);
  const code = (f) => /^lib[a-z]+\/.*\.(c|S|asm|cpp)$/.test(f) || (knowsHeaders && header(f));
  const touched = [...new Set(commits.flatMap((c) => c.files || []))];
  const codeFiles = touched.filter(code);
  // What a fix changes is known only when every fix commit was found.
  const resolved = commits.every((c) => c.inRelease !== undefined) && (knowsHeaders || !touched.some(header));
  if (resolved && codeFiles.length && codeFiles.every((f) => !sources.has(f))) {
    return {
      reason: "ffmpeg-upstream-not-built",
      notes: `Its fix changes ${codeFiles.join(", ")}, which OST's FFmpeg doesn't compile (usr/share/doc/ffmpeg/SOURCES).`,
    };
  }
  // A fix only to the command-line tools (fftools/), which aren't built.
  if (resolved && touched.some((f) => f.startsWith("fftools/")) && touched.every((f) => !f.startsWith("lib"))) {
    return { reason: "ffmpeg-cli-tool", notes: `Its fix changes only ${touched.filter((f) => f.startsWith("fftools/")).join(", ")}.` };
  }
  if (!codeFiles.length) {
    const named = namedFiles(record.details || record.summary, treeFiles).filter(code);
    if (named.length && named.every((f) => !sources.has(f))) {
      return {
        reason: "ffmpeg-upstream-not-built",
        notes: `The flaw is in ${named.join(", ")} (the record's description), which OST's FFmpeg doesn't compile (usr/share/doc/ffmpeg/SOURCES).`,
      };
    }
  }
  // Fixed when the release has every fix commit: as itself, cherry-picked,
  // or as a commit with the same subject (a backport to another branch and
  // the release's own copy are the same patch).
  const known = commits.filter((c) => c.inRelease !== undefined);
  if (known.length && known.length === commits.length && known.every((c) => c.inRelease)) {
    const list = known.map((c) => (c.as && c.as !== c.sha ? `${c.sha.slice(0, 10)} (as ${c.as.slice(0, 10)})` : c.sha.slice(0, 10)));
    return { reason: "ffmpeg-upstream-fixed", notes: `FFmpeg ${version} has the fix: ${list.join(", ")}.` };
  }
  const v = fixedInBranch(record.details || record.summary, version);
  if (v && cmpDotted(v, version) <= 0) {
    return { reason: "ffmpeg-upstream-fixed", notes: `Fixed in FFmpeg ${v} (the record's affected versions); OST bundles ${version}.` };
  }
  return undefined;
}

function git(repo, ...a) {
  return execFileSync("git", ["-C", repo, ...a], { encoding: "utf8", maxBuffer: 1 << 28 }).trim();
}

function args(argv) {
  const a = {};
  for (let i = 0; i < argv.length; i++) {
    const k = argv[i].replace(/^--/, "");
    if (k === "write") a.write = true;
    else a[k] = argv[++i];
  }
  if (!a.repo || !a.sources) throw new Error("usage: ffmpeg-triage.mjs --repo <FFmpeg clone> --sources <SOURCES> [--security-page <file>] [--cache <dir>] [--write]");
  return a;
}

// Every known FFmpeg vulnerability, as build-vex.mjs collects them for the
// upstream build (ffmpegRecords there).
async function main() {
  const a = args(process.argv.slice(2));
  if (a.cache) mkdirSync(a.cache, { recursive: true });
  const info = readFileSync(join(dirname(a.sources), "BUILD-INFO"), "utf8");
  const version = /^version: (.+)$/m.exec(info)?.[1];
  if (!version) throw new Error("BUILD-INFO has no version");
  const tag = `n${version}`;
  git(a.repo, "rev-parse", "--verify", `${tag}^{commit}`);
  const sources = new Set(readFileSync(a.sources, "utf8").split("\n").filter(Boolean));
  const tree = new Set(git(a.repo, "ls-tree", "-r", "--name-only", tag).split("\n").filter((f) => /^lib[a-z]+\//.test(f)));
  // Commits cherry-picked into the release's history, by their original.
  const picked = new Map();
  const log = git(a.repo, "log", "--format=%H%x00%B%x01", tag);
  for (const entry of log.split("\x01")) {
    const [sha, body] = entry.trim().split("\x00");
    for (const m of (body || "").matchAll(/cherry picked from commit ([0-9a-f]{40})/g)) picked.set(m[1], sha);
  }
  // Every commit in the release's history by subject and author date: the
  // same patch under another commit id (a backport, or master's original
  // of a branch fix) keeps both. The subject alone isn't enough: an old
  // commit with a generic one ("avformat/mov: fix memory leak") would
  // match a newer fix the release doesn't have.
  const patches = new Set(git(a.repo, "log", "--format=%s%x00%at", tag).split("\n").filter(Boolean));
  const page = a["security-page"] ? securityPageCommits(readFileSync(a["security-page"], "utf8")) : undefined;
  const facts = new Map();
  const fact = (short) => {
    if (facts.has(short)) return facts.get(short);
    let f;
    try {
      const sha = git(a.repo, "rev-parse", "--verify", `${short}^{commit}`);
      let inRelease = picked.has(sha) || patches.has(git(a.repo, "log", "-1", "--format=%s%x00%at", sha));
      if (!inRelease) {
        try {
          git(a.repo, "merge-base", "--is-ancestor", sha, tag);
          inRelease = true;
        } catch {
          inRelease = false;
        }
      }
      const files = git(a.repo, "show", "--name-only", "--format=", sha).split("\n").filter(Boolean);
      f = { sha, inRelease, as: picked.get(sha), files };
    } catch {
      f = { sha: short, inRelease: undefined, files: [] };
    }
    facts.set(short, f);
    return f;
  };

  const triage = JSON.parse(readFileSync(TRIAGE, "utf8"));
  triage.upstream ??= {};
  triage.upstream.ffmpeg ??= { ids: {} };
  const ids = triage.upstream.ffmpeg.ids;
  const open = [];
  const counts = {};
  for (const id of await ffmpegRecordIds(a.cache, version)) {
    const record = await vulnRecord(a.cache, id);
    const { name } = vulnName(record);
    if (ids[name]?.manual && (!ids[name].versions || ids[name].versions.includes(version))) continue;
    const d = decide(record, version, fixCommits(record, page).map(fact), sources, tree);
    if (!d) {
      // Undecided for this version: none yet, or one made for another.
      if (!ids[name] || (ids[name].versions && !ids[name].versions.includes(version))) open.push(`${name}: ${(record.details || record.summary || "").slice(0, 160)}`);
      continue;
    }
    counts[d.reason] = (counts[d.reason] || 0) + 1;
    ids[name] = { ...d, versions: [version] };
  }
  console.log(`FFmpeg ${version}:`, counts);
  if (open.length) console.log(`Left for a person (${open.length}):\n  ${open.join("\n  ")}`);
  if (a.write) {
    triage.upstream.ffmpeg.ids = Object.fromEntries(Object.entries(ids).sort(([x], [y]) => x.localeCompare(y)));
    writeFileSync(TRIAGE, `${JSON.stringify(triage, null, 2)}\n`);
  }
}

if (import.meta.url === pathToFileURL(process.argv[1] || "").href && existsSync(TRIAGE)) await main();
