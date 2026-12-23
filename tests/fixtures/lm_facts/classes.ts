// J105-LM8 (classes): written from the unit's probes; the answer beside it is Node's.
const S = (v: any): string => JSON.stringify(v, (_k, x) => x === undefined ? 'U' : typeof x === 'bigint' ? `${x}n` : x) ?? 'UU';
const T = (f: () => any): string => { try { return S(f()); } catch (e: any) { return `${e.name}: ${e.message}`; } };
class K { split(x: any, n?: any): any { return n === undefined ? 40 : { length: 7, a: 1 }; } sort(f?: any): any { return 41; } }
function p_sort_class(): string {
const o: any = new K(); const r = o.sort(); const r2 = o.sort((a: any, b: any) => a - b); return S([r + 1, typeof r, r2 + 1, typeof r2, Array.isArray(r2)]);
}
function p_split_class(): string {
const s = `${1}a,b`; const y = s.split(','); const z = (new K() as any).split(','); return S([y.length, y[0] + 1, z + 1]);
}
function p_split_two(): string { const k: any = new K(); const r = k.split('a', 1); return S([r.length, typeof r, Array.isArray(r)]); }
export function probe(): string {
  return [p_sort_class, p_split_class, p_split_two].map((p) => p()).join('\n');
}
