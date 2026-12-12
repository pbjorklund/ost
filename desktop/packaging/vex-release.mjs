#!/usr/bin/env node
// A release's copy of OST's VEX (docs/security/vex/ost.openvex.json, made by
// tools/vex/build-vex.mjs): the statements whose bundled libraries this
// release bundles at the same versions (by the purls in its
// ost-<version>-bundled-libraries.cdx.json), about this release's version.
// Statements on the Flatpak's QtWebEngine (pkg:generic/qt/qtwebengine purls) are kept as
// they are. The release workflow attaches it beside the SBOMs.
//
//   node desktop/packaging/vex-release.mjs <ost.openvex.json> <bundled-libraries.cdx.json> <version> <out>
//
// It prints how many statements no longer match: the VEX was triaged against
// other library versions, and docs/security/vex/README.md says how to
// refresh it. The output is reproducible (SOURCE_DATE_EPOCH's timestamp).
import { readFileSync, writeFileSync } from "node:fs";
import { pathToFileURL } from "node:url";

const PRODUCT = "pkg:github/RandyNorthrup/ost";

// `dropped` counts the statements that lost a bundled library (the VEX was
// triaged against other versions); `matched` those that kept one, which a
// release's VEX needs at least one of (the Flatpak's statements alone don't
// describe the AppImage).
export function releaseVex(vex, sbom, version, { epochSeconds } = {}) {
  const shipped = new Set((sbom.components || []).map((c) => c.purl).filter(Boolean));
  // The Flatpak's QtWebEngine (it isn't in the AppImage's SBOM) stays;
  // every other subcomponent, a library built from an upstream release
  // (pkg:generic/ffmpeg@...) included, stays only when this release
  // bundles that exact version.
  const flatpak = (id) => id.startsWith("pkg:generic/qt/qtwebengine@");
  let dropped = 0;
  let matched = 0;
  const statements = [];
  for (const s of vex.statements) {
    let lost = false;
    let kept = false;
    const products = s.products
      .map((p) => {
        const subcomponents = (p.subcomponents || []).filter((c) => {
          if (flatpak(c["@id"])) return true;
          if (shipped.has(c["@id"])) return (kept = true);
          lost = true;
          return false;
        });
        return { ...p, "@id": `${PRODUCT}@v${version}`, subcomponents };
      })
      .filter((p) => p.subcomponents.length);
    if (lost) dropped++;
    if (kept) matched++;
    if (products.length) statements.push({ ...s, products });
  }
  const timestamp = new Date((epochSeconds ?? Math.floor(Date.now() / 1000)) * 1000).toISOString().replace(/\.\d{3}Z$/, "Z");
  const doc = {
    ...vex,
    "@id": `https://github.com/RandyNorthrup/ost/releases/download/v${version}/ost-${version}.openvex.json`,
    timestamp,
    last_updated: timestamp,
    statements,
  };
  return { doc, dropped, matched };
}

if (import.meta.url === pathToFileURL(process.argv[1] || "").href) {
  const [vexPath, sbomPath, version, out] = process.argv.slice(2);
  if (!out) {
    console.error("usage: vex-release.mjs <ost.openvex.json> <bundled-libraries.cdx.json> <version> <out>");
    process.exit(2);
  }
  const epoch = process.env.SOURCE_DATE_EPOCH ? Number(process.env.SOURCE_DATE_EPOCH) : undefined;
  const { doc, dropped, matched } = releaseVex(JSON.parse(readFileSync(vexPath, "utf8")), JSON.parse(readFileSync(sbomPath, "utf8")), version, { epochSeconds: epoch });
  if (!matched) {
    console.error("error: no VEX statement names a library this release bundles (at its version): refresh docs/security/vex/ost.openvex.json");
    process.exit(1);
  }
  writeFileSync(out, `${JSON.stringify(doc)}\n`);
  console.log(`${out}: ${doc.statements.length} statements`);
  if (dropped) {
    console.log(`::warning::${dropped} VEX statements name library versions this release doesn't bundle: refresh docs/security/vex/ost.openvex.json (docs/security/vex/README.md)`);
  }
}
