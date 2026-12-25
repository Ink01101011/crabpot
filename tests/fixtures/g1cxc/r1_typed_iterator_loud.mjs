export function probe() { return Symbol.iterator in new Uint8Array(1); }
