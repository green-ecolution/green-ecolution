export const WASTE = 'waste'

// The manifest and the contribution sit in the core bundle next to the registry. The public
// surface of bins reaches back to that registry, so they spell the inventory out; a test pins
// the two to the constants bins publishes.
export const BINS_MODULE = 'bins'
export const BIN_KIND = 'bin'
