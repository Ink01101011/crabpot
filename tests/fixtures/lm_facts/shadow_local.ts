// J105-LM8 (shadow_local): written from the unit's probes; the answer beside it is Node's.
const S = (v: any): string => JSON.stringify(v, (_k, x) => x === undefined ? 'U' : typeof x === 'bigint' ? `${x}n` : x) ?? 'UU';
const T = (f: () => any): string => { try { return S(f()); } catch (e: any) { return `${e.name}: ${e.message}`; } };
function p_narrow_shadow_local(): string {
const Array: any = { isArray: (v: any) => true }; const Number: any = { isFinite: (v: any) => true, isInteger: (v: any) => true }; const x: any = 'str'; return S([Array.isArray(x) ? x + 1 + x.length : 'n', Number.isFinite(x) ? x + 1 : 'n', Number.isInteger(x) ? x + 1 : 'n', [1.5].every((q) => Number.isInteger(q))]);
}
function p_narrow_shadow_param(): string {
const f = (x: any, Array: any, Number: any) => [Array.isArray(x) ? x + 1 : 'n', Number.isFinite(x) ? x + 1 : 'n', Number.isInteger(x) ? T(() => x.length) : 'n']; return S(f('s', { isArray: () => true }, { isFinite: () => true, isInteger: () => true }));
}
export function probe(): string {
  return [p_narrow_shadow_local, p_narrow_shadow_param].map((p) => p()).join('\n');
}
