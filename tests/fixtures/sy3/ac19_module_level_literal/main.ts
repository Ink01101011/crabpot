let hits = 0;
const cfg = { get mode() { hits++; return 'prod'; } };
export function probe(): string { return JSON.stringify([cfg.mode, cfg.mode, hits]); }
