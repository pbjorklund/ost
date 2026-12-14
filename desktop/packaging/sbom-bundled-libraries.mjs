#!/usr/bin/env node
// A CycloneDX 1.6 SBOM of the system libraries OST's AppImage (and the
// tarball and AUR ost-bin, made from it) bundles, from the AppImage's own
// BUNDLED-LIBRARIES.md (desktop/packaging/bundled-libraries.sh): every
// Ubuntu package a bundled file came from, at its exact version and source
// package, the libraries from an upstream release (FFmpeg, built by
// build-ffmpeg.sh), and the components of the AppImage runtime. The crates compiled
// into ost-desktop and teams-cli are in their own SBOMs (cargo-cyclonedx),
// which the root component points to. The release workflow attaches all
// three to the release (SECURITY.md, "Software bill of materials").
//
//   node desktop/packaging/sbom-bundled-libraries.mjs <BUNDLED-LIBRARIES.md> <version> <out.cdx.json>
//
// The output is reproducible: the timestamp is SOURCE_DATE_EPOCH's (else
// now) and the serial number is derived from the content.
import { createHash } from "node:crypto";
import { readFileSync, writeFileSync } from "node:fs";
import { pathToFileURL } from "node:url";

const REPO = "https://github.com/RandyNorthrup/ost";

// OST Sans, OST's UI font (TASK-0727): Selawik 1.01, renamed and with its
// Semibold's advance widths scaled (desktop/assets/fonts/FONTLOG.txt), compiled
// into ost-desktop as Qt resources. Its files' SHA-256 come from
// tools/fonts/ost-sans.sha256; Selawik's are the pinned build inputs.
const OST_SANS_VERSION = "1.0";
const SELAWIK = {
  version: "1.01",
  url: "https://github.com/microsoft/Selawik",
  sha256: {
    "selawk.ttf": "e9d98518d8ac2817782a9a382430463a2e0793ea68350b695bb727d9a830ee1c",
    "selawksb.ttf": "0a9e9d0549a10f24bef9b3a29e06fe6e0b5c21e7a784c503b048a307841a7783",
    "selawkb.ttf": "f0db5e174a90e0956ad7d2844bdca1d5e6da92ec65b2c04e57ba9b180668c904",
    "selawksl.ttf": "8620960344f12093482cded984a1aafa5a57d24cbf7e9299da125ccf0e9d4102",
    "selawkl.ttf": "8e19d073091a1e869b5b0d48b925e605c0a4c6ece7df7b22a364fb065314c4c5",
  },
};
export function ostSansComponent(manifest) {
  const files = manifest
    .split("\n")
    .filter((l) => l.trim())
    .map((l) => {
      const [sha256, name] = l.split(/\s+/);
      if (!/^[0-9a-f]{64}$/.test(sha256) || !/^OSTSans-[A-Za-z]+\.ttf$/.test(name)) throw new Error(`malformed ost-sans.sha256 line: ${l}`);
      return { name, sha256 };
    });
  if (files.length !== 5) throw new Error(`ost-sans.sha256 lists ${files.length} files, not 5`);
  return {
    type: "file",
    "bom-ref": `font:ost-sans@${OST_SANS_VERSION}`,
    name: "ost-sans",
    version: OST_SANS_VERSION,
    description: "OST's UI font: Selawik 1.01 renamed, its Semibold's advance widths scaled by 1/1.0165 (outlines unchanged)",
    licenses: [{ license: { id: "OFL-1.1" } }],
    copyright: "Copyright 2015 Microsoft Corporation (Reserved Font Name Selawik); modifications copyright 2026 Randy Northrup",
    hashes: files.map((f) => ({ alg: "SHA-256", content: f.sha256 })),
    pedigree: {
      ancestors: [
        {
          type: "file",
          "bom-ref": `font:selawik@${SELAWIK.version}`,
          name: "selawik",
          version: SELAWIK.version,
          supplier: { name: "Microsoft Corporation" },
          licenses: [{ license: { id: "OFL-1.1" } }],
          hashes: Object.values(SELAWIK.sha256).map((h) => ({ alg: "SHA-256", content: h })),
          externalReferences: [{ type: "vcs", url: SELAWIK.url }],
        },
      ],
      notes: "Renamed (Reserved Font Name), DSIG dropped, Semibold advance widths scaled; built by tools/fonts/build_ost_sans.py",
    },
    externalReferences: [{ type: "vcs", url: `${REPO}/tree/main/tools/fonts` }],
    properties: [
      { name: "ost:bundled-files", value: files.map((f) => f.name).join(", ") },
      { name: "ost:compiled-into", value: "ost-desktop (Qt resources)" },
      { name: "ost:licence-file", value: "desktop/assets/fonts/OFL.txt" },
    ],
  };
}
const DISTRO = "ubuntu-26.04";

// The rows of every Markdown table under the heading that starts with
// `heading` (until the next heading), as arrays of trimmed cells, without
// the header and separator rows.
function tableRows(md, heading) {
  const lines = md.split("\n");
  const start = lines.findIndex((l) => /^#+ /.test(l) && l.replace(/^#+ /, "").startsWith(heading));
  if (start < 0) return [];
  const rows = [];
  for (const line of lines.slice(start + 1)) {
    if (/^#+ /.test(line)) break;
    if (!line.startsWith("|")) continue;
    const cells = line.replace(/^\|/, "").replace(/\|\s*$/, "").split("|").map((c) => c.trim());
    if (cells.every((c) => /^:?-+:?$/.test(c))) continue;
    rows.push(cells);
  }
  return rows.slice(1); // the header
}

// A Package URL (purl-spec) for an Ubuntu binary package.
export function debPurl(name, version, sourceName, sourceVersion) {
  const enc = (s) => encodeURIComponent(s).replace(/%3A/g, ":");
  let purl = `pkg:deb/ubuntu/${enc(name)}@${enc(version)}?distro=${DISTRO}`;
  if (sourceName && (sourceName !== name || sourceVersion !== version)) {
    purl += `&upstream=${encodeURIComponent(`${sourceName}@${sourceVersion}`)}`;
  }
  return purl;
}

// The packages and runtime components BUNDLED-LIBRARIES.md lists.
export function parseBundledLibraries(md) {
  const title = md.split("\n").find((l) => l.startsWith("# ")) || "";
  if (!/^# Libraries bundled in OST /.test(title)) {
    throw new Error("not a BUNDLED-LIBRARIES.md (no '# Libraries bundled in OST ...' title)");
  }
  const packages = tableRows(md, "Libraries bundled in OST").map((c) => {
    if (c.length < 5 || !c[0] || !c[1]) throw new Error(`malformed package row: | ${c.join(" | ")} |`);
    return { name: c[0], version: c[1], sourceName: c[2], sourceVersion: c[3], files: c[4] };
  });
  if (packages.length === 0) throw new Error("BUNDLED-LIBRARIES.md lists no packages");
  const runtime = tableRows(md, "The AppImage runtime").map((c) => {
    if (c.length < 4 || !c[0]) throw new Error(`malformed runtime row: | ${c.join(" | ")} |`);
    return { name: c[0], version: c[1], licence: c[2], upstream: c[3] };
  });
  const upstream = tableRows(md, "From upstream releases").map((c) => {
    if (c.length < 7 || !/^[A-Z]/.test(c[0]) || !c[1] || !/^https:\/\//.test(c[3]) || !/^[0-9a-f]{64}$/.test(c[4]) || !c[5]) {
      throw new Error(`malformed upstream row: | ${c.join(" | ")} |`);
    }
    return { name: c[0], version: c[1], licence: c[2], source: c[3], sha256: c[4], builtBy: c[5], files: c[6] };
  });
  return { packages, runtime, upstream };
}

// A Package URL for a library from an upstream release (built here from its
// tarball, or the project's own binaries): pkg:generic/<name>@<version> with
// the source tarball's address and SHA-256.
export function upstreamPurl(name, version, source, sha256) {
  return `pkg:generic/${encodeURIComponent(name.toLowerCase())}@${encodeURIComponent(version)}` +
    `?download_url=${encodeURIComponent(source)}&checksum=sha256:${sha256}`;
}

function serialNumber(content) {
  const h = createHash("sha256").update(content).digest("hex");
  // An RFC 4122 variant, version 5-style UUID from the content's hash.
  const v = `5${h.slice(13, 16)}`;
  const variant = ((parseInt(h[16], 16) & 0x3) | 0x8).toString(16) + h.slice(17, 20);
  return `urn:uuid:${h.slice(0, 8)}-${h.slice(8, 12)}-${v}-${variant}-${h.slice(20, 32)}`;
}

export function buildSbom(md, version, { epochSeconds } = {}) {
  const { packages, runtime, upstream } = parseBundledLibraries(md);
  const timestamp = new Date((epochSeconds ?? Math.floor(Date.now() / 1000)) * 1000)
    .toISOString()
    .replace(/\.\d{3}Z$/, "Z");
  const rootRef = `ost-appimage@${version}`;
  const tag = `v${version}`;
  const components = [];
  for (const p of packages) {
    const component = {
      type: "library",
      "bom-ref": `deb:${p.name}@${p.version}`,
      name: p.name,
      version: p.version,
      purl: debPurl(p.name, p.version, p.sourceName, p.sourceVersion),
      supplier: { name: "Ubuntu" },
      properties: [
        { name: "ost:source-package", value: p.sourceName },
        { name: "ost:source-version", value: p.sourceVersion },
        { name: "ost:bundled-files", value: p.files },
        { name: "ost:licence-file", value: `usr/share/doc/${p.name}/copyright` },
      ],
    };
    components.push(component);
  }
  for (const u of upstream) {
    components.push({
      type: "library",
      "bom-ref": `upstream:${u.name.toLowerCase()}@${u.version}`,
      name: u.name.toLowerCase(),
      version: u.version,
      purl: upstreamPurl(u.name, u.version, u.source, u.sha256),
      supplier: { name: u.name },
      licenses: [{ license: { id: u.licence } }],
      hashes: [{ alg: "SHA-256", content: u.sha256 }],
      externalReferences: [{ type: "distribution", url: u.source }],
      properties: [
        { name: "ost:upstream-component", value: u.name.toLowerCase() },
        { name: "ost:built-by", value: u.builtBy },
        { name: "ost:bundled-files", value: u.files },
        { name: "ost:licence-file", value: `usr/share/doc/${u.name.toLowerCase()}/` },
        { name: "ost:build-info", value: `usr/share/doc/${u.name.toLowerCase()}/BUILD-INFO` },
      ],
    });
  }
  for (const r of runtime) {
    const component = {
      type: "library",
      "bom-ref": `appimage-runtime:${r.name}`,
      name: r.name,
      version: r.version,
      licenses: r.licence ? [{ license: { name: r.licence } }] : undefined,
      externalReferences: /^https?:\/\//.test(r.upstream) ? [{ type: "website", url: r.upstream }] : undefined,
      properties: [{ name: "ost:part-of", value: "AppImage type2-runtime (statically linked)" }],
    };
    components.push(JSON.parse(JSON.stringify(component)));
  }
  components.push(ostSansComponent(readFileSync(new URL("../../tools/fonts/ost-sans.sha256", import.meta.url), "utf8")));
  const bom = {
    bomFormat: "CycloneDX",
    specVersion: "1.6",
    serialNumber: "",
    version: 1,
    metadata: {
      timestamp,
      tools: {
        components: [
          {
            type: "application",
            name: "sbom-bundled-libraries.mjs",
            description: "OST's BUNDLED-LIBRARIES.md to CycloneDX",
            externalReferences: [{ type: "vcs", url: REPO }],
          },
        ],
      },
      component: {
        type: "application",
        "bom-ref": rootRef,
        name: "OST AppImage",
        version,
        description:
          "The system libraries OST's AppImage, its tarball and AUR ost-bin bundle (Ubuntu 26.04 builds, " +
          "and FFmpeg built from its upstream release) and its runtime. The Rust crates in ost-desktop and " +
          "teams-cli are in their own SBOMs.",
        licenses: [{ license: { id: "MIT" } }],
        externalReferences: [
          { type: "vcs", url: REPO },
          { type: "bom", url: `${REPO}/releases/download/${tag}/ost-desktop-${version}.cdx.json`, comment: "ost-desktop's crates" },
          { type: "bom", url: `${REPO}/releases/download/${tag}/teams-cli-${version}.cdx.json`, comment: "teams-cli's crates" },
          {
            type: "source-distribution",
            url: `${REPO}/releases/tag/${tag}`,
            comment: `the bundled libraries' source: ost-${version}-bundled-libraries-source.tar`,
          },
        ],
      },
    },
    components,
    dependencies: [
      { ref: rootRef, dependsOn: components.map((c) => c["bom-ref"]) },
      ...components.map((c) => ({ ref: c["bom-ref"], dependsOn: [] })),
    ],
  };
  bom.serialNumber = serialNumber(JSON.stringify({ ...bom, serialNumber: "" }));
  return bom;
}

function main(argv) {
  if (argv.length !== 3) {
    console.error("usage: sbom-bundled-libraries.mjs <BUNDLED-LIBRARIES.md> <version> <out.cdx.json>");
    process.exit(2);
  }
  const [mdPath, version, out] = argv;
  const epoch = process.env.SOURCE_DATE_EPOCH ? Number(process.env.SOURCE_DATE_EPOCH) : undefined;
  const bom = buildSbom(readFileSync(mdPath, "utf8"), version, { epochSeconds: epoch });
  writeFileSync(out, `${JSON.stringify(bom, null, 2)}\n`);
  const runtime = bom.components.filter((c) => c["bom-ref"].startsWith("appimage-runtime:")).length;
  const upstream = bom.components.filter((c) => c["bom-ref"].startsWith("upstream:")).length;
  console.log(`${out}: ${bom.components.length - runtime - upstream} Ubuntu packages, ${upstream} from upstream releases, ${runtime} runtime components`);
}

if (import.meta.url === pathToFileURL(process.argv[1] || "").href) main(process.argv.slice(2));
