const own = { startsWith: (...a: any[]) => a, endsWith(a: any) { return { a, k: this.k }; }, k: 4, slice: (a: any) => a };
export function sw(o: any) { return o.startsWith('a'); } export function ew(o: any) { return o.endsWith('b'); }
export function cond(o: any) { return o.startsWith('a') ? 1 : 2; }
const er = (f: any) => { try { return f(); } catch (e: any) { return e.name + ':' + e.message; } };
export function probe(): string { return JSON.stringify([sw(own), ew(own), sw('ab'), ew('ab'), sw('b'), cond(own), cond('b'), cond({ startsWith: () => 0 }), er(() => sw(null)), er(() => sw({ k: 1 })), er(() => ({} as any).slice(1)), er(() => ({ a: 1, ...own.startsWith } as any).slice(1)), er(() => ({ a: { b: 1 } } as any).slice(1))]); }
