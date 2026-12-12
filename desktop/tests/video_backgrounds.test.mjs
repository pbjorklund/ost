// The background effects pane's tiles and banners as Teams builds them
// (TASK-0641). `node --test desktop/tests/`.
import { test } from "node:test";
import assert from "node:assert/strict";
import { tiles, banner, offeredTenant, NO_FILTERS, BLUR_ONLY, BLUR_AND_DEFAULT, ALL_FILTERS, applied, quickImages } from "../qml/video_backgrounds.mjs";

const img = id => ({ id });
const kinds = list => list.map(x => x.type + (x.data ? ":" + x.data.id : ""));
const base = { tenantOn: true, mandatoryTenant: true, tenant: [img("t1"), img("t2")], ms: [img("m1")], user: [img("u1")] };

test("All filters: the operations, the selected one, then the organization's, Microsoft's and yours", () => {
    assert.deepEqual(kinds(tiles({ ...base, policy: ALL_FILTERS })), ["ops", "tenant:t1", "tenant:t2", "ms:m1", "user:u1"]);
    // The selected one comes first and isn't repeated.
    assert.deepEqual(kinds(tiles({ ...base, policy: ALL_FILTERS, mru: { type: "ms", data: img("m1") } })), ["ops", "ms:m1", "tenant:t1", "tenant:t2", "user:u1"]);
    // No organization images without Teams' flag.
    assert.deepEqual(kinds(tiles({ ...base, policy: ALL_FILTERS, tenantOn: false })), ["ops", "ms:m1", "user:u1"]);
});

test("Blur and default backgrounds: no uploads; Blur only: the organization's alone", () => {
    assert.deepEqual(kinds(tiles({ ...base, policy: BLUR_AND_DEFAULT })), ["ops", "tenant:t1", "tenant:t2", "ms:m1"]);
    assert.deepEqual(kinds(tiles({ ...base, policy: BLUR_ONLY })), ["ops", "tenant:t1", "tenant:t2"]);
    // Without the mandatory-organization flag those policies show none of them.
    assert.deepEqual(kinds(tiles({ ...base, policy: BLUR_ONLY, mandatoryTenant: false })), ["ops"]);
});

test("No filters: None (unless blur is mandatory) and the organization's images", () => {
    assert.deepEqual(kinds(tiles({ ...base, policy: NO_FILTERS })), ["none", "tenant:t1", "tenant:t2"]);
    assert.deepEqual(kinds(tiles({ ...base, policy: NO_FILTERS, mandatoryBlur: true })), ["tenant:t1", "tenant:t2"]);
});

test("A required organization image is the only tile", () => {
    const t = offeredTenant([{ id: "a" }, { id: "b", isRequired: true }], true);
    assert.deepEqual(t.images.map(x => x.id), ["b"]);
    assert.ok(t.required);
    assert.deepEqual(kinds(tiles({ ...base, policy: ALL_FILTERS, required: true, mru: { type: "tenant", data: img("b") } })), ["tenant:b"]);
    // The flag off: everything offered.
    assert.equal(offeredTenant([{ id: "a" }, { id: "b", isRequired: true }], false).images.length, 2);
});

test("Banners: Blur by the org, or managed settings when the policy limits to the organization's images", () => {
    assert.equal(banner({ bannerOn: true, mandatoryBlur: true }), "blur");
    assert.equal(banner({ bannerOn: true, mandatoryTenant: true, tenantOn: true, policy: BLUR_ONLY, tenantCount: 2 }), "custom");
    assert.equal(banner({ bannerOn: true, mandatoryTenant: true, tenantOn: true, policy: ALL_FILTERS, tenantCount: 2 }), "");
    assert.equal(banner({ bannerOn: true, mandatoryTenant: true, tenantOn: true, policy: BLUR_ONLY, tenantCount: 0 }), "");
    assert.equal(banner({ bannerOn: true, required: true }), "custom");
    assert.equal(banner({ bannerOn: false, mandatoryBlur: true }), "");
});

test("What applies: a required image, Blur for None under mandatory blur, Blur for an image no longer offered", () => {
    assert.equal(applied("Microsoft_x", { requiredId: "tenant:b" }), "tenant:b");
    assert.equal(applied("none", { mandatoryBlur: true }), "blur");
    assert.equal(applied("", { mandatoryBlur: true }), "blur");
    assert.equal(applied("Microsoft_x", { mandatoryBlur: true }), "Microsoft_x");
    assert.equal(applied("tenant:gone", { tenantLoaded: true, tenantIds: ["tenant:a"] }), "blur");
    // Before the organization's images load, the choice stands.
    assert.equal(applied("tenant:gone", { tenantLoaded: false, tenantIds: [] }), "tenant:gone");
    assert.equal(applied("", {}), "none");
});

test("Quick pickers: the organization's images, then Microsoft's when the policy shows them", () => {
    const t = [{ id: "tenant:a" }], c = [{ id: "m1" }, { id: "m2" }, { id: "m3" }];
    assert.deepEqual(quickImages(t, c, true, 2).map(x => x.id), ["tenant:a", "m1"]);
    assert.deepEqual(quickImages(t, c, false, 4).map(x => x.id), ["tenant:a"]);
    assert.deepEqual(quickImages([], c, true, 4).map(x => x.id), ["m1", "m2", "m3"]);
});
