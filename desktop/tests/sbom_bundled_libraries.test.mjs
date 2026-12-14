// The AppImage's bundled-libraries SBOM (desktop/packaging/sbom-bundled-libraries.mjs):
// BUNDLED-LIBRARIES.md, as bundled-libraries.sh writes it, to CycloneDX 1.6.
import { test } from "node:test";
import assert from "node:assert/strict";
import { buildSbom, debPurl, parseBundledLibraries, upstreamPurl } from "../packaging/sbom-bundled-libraries.mjs";

// The shape bundled-libraries.sh writes (shortened).
const MD = `# Libraries bundled in OST 0.4.3's AppImage

Unmodified Ubuntu 26.04 builds, linked dynamically. Each package's
copyright and licence terms are in usr/share/doc/<package>/copyright

| Package | Version | Source package | Source version | Files |
|---|---|---|---|---|
| libqt6core6t64 | 6.10.1+dfsg-3ubuntu1 | qt6-base | 6.10.1+dfsg-3ubuntu1 | lib/libQt6Core.so.6 |
| libssl3t64 | 3.5.3-1ubuntu2 | openssl | 3.5.3-1ubuntu2 | lib/libssl.so.3, lib/libcrypto.so.3 |
| libzstd1 | 1.5.7+dfsg-2 | libzstd | 1.5.7+dfsg-2 | lib/libzstd.so.1 |

## From upstream releases

Not Ubuntu's.

| Component | Version | Licence | Source | SHA-256 | Built by | Files |
|---|---|---|---|---|---|---|
| FFmpeg | 8.1.4 | GPL-2.0-or-later | https://ffmpeg.org/releases/ffmpeg-8.1.4.tar.xz | 8155bdaf6640bfcec206d543a152832d1737a225eb64edf7d9e4f912f0f04bac | OST's release build (desktop/packaging/build-ffmpeg.sh) | lib/libavcodec.so.62, lib/libavutil.so.60 |

## The AppImage runtime

The start of the AppImage file is AppImage's type2-runtime.

| Component | Version | Licence | Upstream |
|---|---|---|---|
| AppImage type2-runtime | 20251108 (commit dd6cebed) | MIT | https://github.com/AppImage/type2-runtime |
| FUSE (libfuse) | 3.15.0, with type2-runtime's patch | LGPL-2.1 | https://github.com/libfuse/libfuse |
`;

test("every package row and runtime row is read", () => {
  const { packages, runtime } = parseBundledLibraries(MD);
  assert.deepEqual(
    packages.map((p) => [p.name, p.version, p.sourceName]),
    [
      ["libqt6core6t64", "6.10.1+dfsg-3ubuntu1", "qt6-base"],
      ["libssl3t64", "3.5.3-1ubuntu2", "openssl"],
      ["libzstd1", "1.5.7+dfsg-2", "libzstd"],
    ],
  );
  assert.equal(packages[1].files, "lib/libssl.so.3, lib/libcrypto.so.3");
  assert.deepEqual(
    runtime.map((r) => [r.name, r.licence]),
    [
      ["AppImage type2-runtime", "MIT"],
      ["FUSE (libfuse)", "LGPL-2.1"],
    ],
  );
});

test("package URLs follow the purl spec for Debian packages", () => {
  assert.equal(
    debPurl("libssl3t64", "3.5.3-1ubuntu2", "openssl", "3.5.3-1ubuntu2"),
    "pkg:deb/ubuntu/libssl3t64@3.5.3-1ubuntu2?distro=ubuntu-26.04&upstream=openssl%403.5.3-1ubuntu2",
  );
  // "+" is percent-encoded; a binary package named as its source has no upstream.
  assert.equal(
    debPurl("libzstd1", "1.5.7+dfsg-2", "libzstd1", "1.5.7+dfsg-2"),
    "pkg:deb/ubuntu/libzstd1@1.5.7%2Bdfsg-2?distro=ubuntu-26.04",
  );
});

test("the SBOM is CycloneDX 1.6 with every component and the root's dependencies", () => {
  const bom = buildSbom(MD, "0.4.3", { epochSeconds: 1764633600 });
  assert.equal(bom.bomFormat, "CycloneDX");
  assert.equal(bom.specVersion, "1.6");
  assert.match(bom.serialNumber, /^urn:uuid:[0-9a-f]{8}-[0-9a-f]{4}-5[0-9a-f]{3}-[89ab][0-9a-f]{3}-[0-9a-f]{12}$/);
  assert.equal(bom.metadata.timestamp, "2025-12-02T00:00:00Z");
  assert.equal(bom.metadata.component.version, "0.4.3");
  assert.equal(bom.components.length, 7);
  // OST Sans (TASK-0727): the shipped files' hashes and Selawik as its ancestor.
  const font = bom.components.find((c) => c["bom-ref"] === "font:ost-sans@1.0");
  assert.deepEqual(font.licenses, [{ license: { id: "OFL-1.1" } }]);
  assert.equal(font.hashes.length, 5);
  assert.equal(font.pedigree.ancestors[0].name, "selawik");
  assert.equal(font.pedigree.ancestors[0].hashes.length, 5);
  const refs = bom.components.map((c) => c["bom-ref"]);
  assert.equal(new Set(refs).size, refs.length, "bom-refs are unique");
  const root = bom.dependencies.find((d) => d.ref === bom.metadata.component["bom-ref"]);
  assert.deepEqual(root.dependsOn, refs);
  const fuse = bom.components.find((c) => c.name === "FUSE (libfuse)");
  assert.deepEqual(fuse.licenses, [{ license: { name: "LGPL-2.1" } }]);
  assert.deepEqual(fuse.externalReferences, [{ type: "website", url: "https://github.com/libfuse/libfuse" }]);
  // The crates' SBOMs are linked from the root.
  const boms = bom.metadata.component.externalReferences.filter((r) => r.type === "bom").map((r) => r.url);
  assert.deepEqual(boms, [
    "https://github.com/RandyNorthrup/ost/releases/download/v0.4.3/ost-desktop-0.4.3.cdx.json",
    "https://github.com/RandyNorthrup/ost/releases/download/v0.4.3/teams-cli-0.4.3.cdx.json",
  ]);
});

test("the same input gives the same SBOM (reproducible)", () => {
  const a = JSON.stringify(buildSbom(MD, "0.4.3", { epochSeconds: 1 }));
  const b = JSON.stringify(buildSbom(MD, "0.4.3", { epochSeconds: 1 }));
  assert.equal(a, b);
  const c = buildSbom(MD.replace("3.5.3-1ubuntu2 |", "3.5.4-1ubuntu1 |"), "0.4.3", { epochSeconds: 1 });
  assert.notEqual(JSON.parse(a).serialNumber, c.serialNumber);
});

test("a file that isn't BUNDLED-LIBRARIES.md, or lists nothing, is refused", () => {
  assert.throws(() => parseBundledLibraries("# Something else\n"), /not a BUNDLED-LIBRARIES\.md/);
  assert.throws(() => parseBundledLibraries("# Libraries bundled in OST 1's AppImage\n\nnothing\n"), /lists no packages/);
  assert.throws(
    () => parseBundledLibraries("# Libraries bundled in OST 1's AppImage\n\n| Package | Version |\n|---|---|\n| libx | |\n"),
    /malformed package row/,
  );
});

test("a library built from an upstream release is a generic purl with its tarball and SHA-256", () => {
  const { upstream } = parseBundledLibraries(MD);
  assert.deepEqual(upstream.map((u) => [u.name, u.version, u.licence]), [["FFmpeg", "8.1.4", "GPL-2.0-or-later"]]);
  assert.equal(
    upstreamPurl("FFmpeg", "8.1.4", "https://ffmpeg.org/releases/ffmpeg-8.1.4.tar.xz", "ab".repeat(32)),
    `pkg:generic/ffmpeg@8.1.4?download_url=https%3A%2F%2Fffmpeg.org%2Freleases%2Fffmpeg-8.1.4.tar.xz&checksum=sha256:${"ab".repeat(32)}`,
  );
  const ff = buildSbom(MD, "0.4.3", { epochSeconds: 1 }).components.find((c) => c.name === "ffmpeg");
  assert.equal(ff["bom-ref"], "upstream:ffmpeg@8.1.4");
  assert.deepEqual(ff.licenses, [{ license: { id: "GPL-2.0-or-later" } }]);
  assert.deepEqual(ff.hashes, [{ alg: "SHA-256", content: "8155bdaf6640bfcec206d543a152832d1737a225eb64edf7d9e4f912f0f04bac" }]);
  assert.equal(ff.properties.find((p) => p.name === "ost:bundled-files").value, "lib/libavcodec.so.62, lib/libavutil.so.60");
  assert.equal(ff.properties.find((p) => p.name === "ost:built-by").value, "OST's release build (desktop/packaging/build-ffmpeg.sh)");
  // No Ubuntu source package: the VEX takes it apart from the Ubuntu ones.
  assert.equal(ff.properties.find((p) => p.name === "ost:source-package"), undefined);
  assert.throws(
    () => parseBundledLibraries(MD.replace("| 8155bdaf", "| nothex")),
    /malformed upstream row/,
  );
});
