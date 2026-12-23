// J105-LM8 (shadow_class): written from the unit's probes; the answer beside it is Node's.
const S = (v: any): string => JSON.stringify(v, (_k, x) => x === undefined ? 'U' : typeof x === 'bigint' ? `${x}n` : x) ?? 'UU';
const T = (f: () => any): string => { try { return S(f()); } catch (e: any) { return `${e.name}: ${e.message}`; } };
class Array { static isArray(v: any) { return true; } }
class Number { static isFinite(v: any) { return true; } static isInteger(v: any) { return true; } }
function p_narrow_shadow_class(): string {
const x: any = 'str'; return S([Array.isArray(x) ? x + 1 + x.length : 'n', Number.isFinite(x) ? x + 1 : 'n', Number.isInteger(x) ? x + 1 : 'n', ['s'].every((q) => Number.isInteger(q as any))]);
}
export function probe(): string {
  return [p_narrow_shadow_class].map((p) => p()).join('\n');
}
