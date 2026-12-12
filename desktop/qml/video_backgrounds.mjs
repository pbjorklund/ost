// The background tiles and policy banners of Teams' background effects
// pane, as Teams builds them (TASK-0641; Teams 26304's video backgrounds
// bundle: `_getGridContentMetaDataBasedOnPolicy` and
// `_getManagedBackgroundMessageKey`, read on 2026-12-11). The policy is
// the tenant's video filters mode, which Teams reads as the ECS calling
// setting customVideoBackgroundsFilterByPolicy.

/// Teams' video filters modes.
export const NO_FILTERS = "NoFilters";
export const BLUR_ONLY = "BlurOnly";
export const BLUR_AND_DEFAULT = "BlurAndDefaultBackgrounds";
export const ALL_FILTERS = "AllFilters";

/// The tiles in order: "ops" (None, Blur, Add new as the policy allows),
/// then the backgrounds as {type, data}: "mru" is the selected one, put
/// first; "tenant" your organization's, "ms" Microsoft's, "user" yours.
/// `o`: {policy, tenantOn (enableTenantMeetingBackgroundImages),
/// mandatoryTenant (enableMandatoryTenantBackground), required (an
/// organization image is required: only those are offered),
/// mandatoryBlur, mru: {type, data} or null, tenant, ms, user}.
export function tiles(o) {
    const id = x => x && (x.id || x.imageId);
    const mru = o.mru || null;
    const notMru = list => (list || []).filter(x => !mru || id(x) !== id(mru.data));
    const tenant = notMru(o.tenant).map(data => ({ type: "tenant", data }));
    const ms = notMru(o.ms).map(data => ({ type: "ms", data }));
    const user = notMru(o.user).map(data => ({ type: "user", data }));
    const orgShown = !!o.mandatoryTenant && !!o.tenantOn;
    const out = [];
    if (o.required && mru && mru.type === "tenant") return [mru];
    switch (o.policy) {
    case NO_FILTERS:
        if (!o.mandatoryBlur) out.push({ type: "none" });
        if (orgShown && mru && mru.type === "tenant") out.push(mru);
        if (orgShown) out.push(...tenant);
        break;
    case BLUR_AND_DEFAULT:
        out.push({ type: "ops" });
        if ((orgShown && mru && mru.type === "tenant") || (mru && mru.type === "ms")) out.push(mru);
        if (orgShown) out.push(...tenant);
        out.push(...ms);
        break;
    case BLUR_ONLY:
        out.push({ type: "ops" });
        if (orgShown && mru && mru.type === "tenant") out.push(mru);
        if (orgShown) out.push(...tenant);
        break;
    default: // AllFilters
        out.push({ type: "ops" });
        if (mru) out.push(mru);
        if (o.tenantOn) out.push(...tenant);
        out.push(...ms);
        out.push(...user);
    }
    return out;
}

/// The banner under the pane's header (Teams'
/// enableManagedBackgroundEffectsBanner): "blur" ("Your org sets
/// background to Blur unless something else is selected."), "custom"
/// ("Some settings are managed by your organization.") or "".
export function banner(o) {
    if (!o.bannerOn) return "";
    if (o.mandatoryBlur) return "blur";
    if (o.required || (o.mandatoryTenant && o.tenantOn && o.policy !== ALL_FILTERS && (o.tenantCount || 0) > 0)) return "custom";
    return "";
}

/// The organization's images Teams offers: all of them, or only the
/// required ones when one is required (enableRequiredTenantBackground).
export function offeredTenant(images, requiredOn) {
    const list = images || [];
    const required = !!requiredOn && list.some(x => x && x.isRequired);
    return { images: required ? list.filter(x => x && x.isRequired) : list, required };
}

/// The background that applies, as Teams' useGetBackgroundEffect works it
/// out: the required organization image whatever was chosen; Blur for
/// None while blur is mandatory; Blur for an organization image the
/// organization no longer offers (once its images have loaded). `o`:
/// {requiredId, mandatoryBlur, tenantLoaded, tenantIds}.
export function applied(current, o) {
    const c = current || "none";
    if (o.requiredId) return o.requiredId;
    if (o.mandatoryBlur && c === "none") return "blur";
    if (c.indexOf("tenant:") === 0 && o.tenantLoaded && (o.tenantIds || []).indexOf(c) < 0) return "blur";
    return c;
}

/// The quick pickers' images (pre-join, the video flyout): the grid's
/// images in its order, the first `n`.
export function quickImages(tenantShown, catalog, showCatalog, n) {
    return (tenantShown || []).concat(showCatalog ? (catalog || []) : []).slice(0, n);
}
