// Only the BBP registry is restored from a coordinator. A donor can have
// announced one extension-free shared cursor, but cannot own any roots.
accelerator.resetProjectCursor = () => {
  if (view.overlayMode || demandInstalled || slots.size || units.size ||
      installing.length || frontiers.length || frontier !== Infinity ||
      initializing.length || path.length || readyExtensions.length)
    throw new Error("dirty macro fork");
  view.catalogCursor = changedThrough = bundleCount = demandEpoch = 0;
};
