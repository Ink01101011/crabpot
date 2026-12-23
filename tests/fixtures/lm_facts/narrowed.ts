// J105-LM8 (narrowed): written from the unit's probes; the answer beside it is Node's.
const S = (v: any): string => JSON.stringify(v, (_k, x) => x === undefined ? 'U' : typeof x === 'bigint' ? `${x}n` : x) ?? 'UU';
const T = (f: () => any): string => { try { return S(f()); } catch (e: any) { return `${e.name}: ${e.message}`; } };
const vals: any[] = [1, 1.5, -0, NaN, Infinity, 1e21, '1', '', null, undefined, true, [1], [], { a: 1 }, 5n, () => 1, new Map(), new Date(0), new Uint8Array(1)];
function p_every_neg(): string {
return S([[1], ['a']].map((xs: any) => [xs.every((q: any) => !Number.isInteger(q)), xs.every((q: any) => typeof q !== 'string')]));
}
function p_every_str(): string {
return S([['a'], [1], [], ['a', null]].map((xs: any) => xs.every((q: any) => typeof q === 'string')));
}
function p_isarray(): string {
return S(vals.map((v: any) => { const x = v; if (Array.isArray(x)) { return [x.length, x.map((y: any) => y + 1), x.join('-')]; } return 'n'; }));
}
function p_isarray_and_neg(): string {
return S(vals.map((v: any) => { const x = v; if (!(Array.isArray(x) && x.length > 0)) { return 't'; } return [x.length, x.map((y: any) => y + 1), x.join('-')]; }));
}
function p_isarray_neg(): string {
return S(vals.map((v: any) => { const x = v; if (!Array.isArray(x)) { return T(() => x.length); } return [x.length, x.map((y: any) => y + 1), x.join('-')]; }));
}
function p_isarray_or(): string {
return S(vals.map((v: any) => { const x = v; if (Array.isArray(x) || typeof x === 'string') { return x.length; } return 'n'; }));
}
function p_isfinite(): string {
return S(vals.map((v: any) => { const x = v; if (Number.isFinite(x)) { return String(BigInt(Math.trunc(x))); } return 'n'; }));
}
function p_isfinite_f(): string {
return S(vals.map((v: any) => { const x = v; if (typeof x === 'number' && Number.isFinite(x)) { return String(BigInt(Math.trunc(x * 0.5))); } return 'n'; }));
}
function p_isfinite_neg(): string {
return S(vals.map((v: any) => { const x = v; if (!Number.isFinite(x)) { return 't'; } return String(BigInt(Math.trunc(x))); }));
}
function p_isfinite_or(): string {
return S(vals.map((v: any) => { const x = v; if (Number.isFinite(x) || x === 'k') { return T(() => String(BigInt(Math.trunc(x)))); } return 'n'; }));
}
function p_isinteger(): string {
return S(vals.map((v: any) => { const x = v; if (Number.isInteger(x)) { return [String(BigInt(Math.trunc(x))), x + 1, x === 1]; } return 'n'; }));
}
function p_isinteger_neg(): string {
return S(vals.map((v: any) => { const x = v; if (!Number.isInteger(x)) { return T(() => String(x === 1.5)); } return [String(BigInt(Math.trunc(x))), x * 2]; }));
}
function p_isinteger_or(): string {
return S(vals.map((v: any) => { const x = v; if (Number.isInteger(x) || Number.isFinite(x)) { return String(BigInt(Math.trunc(x))); } return 'n'; }));
}
function p_narrow_alias(): string {
const A = Array; const N = Number; const x: any = [1]; const y: any = 2.5; return S([A.isArray(x) ? x.length : 'n', N.isFinite(y) ? String(BigInt(Math.trunc(y))) : 'n', N.isInteger(y)]);
}
function p_narrow_loop(): string {
let o = ''; let x: any = [1]; for (let i = 0; i < 3; i++) { if (Array.isArray(x)) { o += x.length; x = 'abc'; } else { o += x + 1; x = [1, 2]; } } return o;
}
function p_narrow_optional(): string {
const x: any = [1]; return S([Array?.isArray(x) ? x.length : 'n', Array.isArray?.(x) ? x.length : 'n']);
}
function p_narrow_param_mutated(): string {
const f = (x: any): any => { if (Array.isArray(x)) { x.push('s'); return x.map((v: any) => v + 1); } return x; }; const a: any[] = [1]; f(a); return S(f(a));
}
function p_narrow_reassign(): string {
let o = ''; let x: any = [1]; if (Array.isArray(x)) { x = 'str'; o += x.length + x + 1; } let y: any = 2.5; if (Number.isFinite(y)) { y = NaN; o += T(() => String(BigInt(Math.trunc(y)))); } return o;
}
function p_narrow_recursive(): string {
const d = (x: any): number => Array.isArray(x) ? 1 + Math.max(0, ...x.map(d)) : 0; return S(d([1, [2, [3]]]));
}
function p_trunc_shadow(): string {
const Math: any = { trunc: (v: any) => 7 }; const y = 2.5; return T(() => String(BigInt(Math.trunc(y))));
}
function p_typeof_bigint(): string {
return S(vals.map((v: any) => { const x = v; if (typeof x === 'bigint') { return String(x + 1n); } return 'n'; }));
}
function p_typeof_boolean(): string {
return S(vals.map((v: any) => { const x = v; if (typeof x === 'boolean') { return x ? 1 : 0; } return 'n'; }));
}
function p_typeof_string(): string {
return S(vals.map((v: any) => { const x = v; if (typeof x === 'string') { return [x.length, x + 1]; } return 'n'; }));
}
function p_typeof_two(): string {
return S(vals.map((v: any) => { const x = v; if (typeof x === 'string' || typeof x === 'bigint') { return `${x}`.length; } return 'n'; }));
}
function p_while_narrow(): string {
let x: any = [1, [2, [3, 's']]]; let o = ''; while (Array.isArray(x)) { o += x.length; x = x[1]; } return o + x;
}
export function probe(): string {
  return [p_every_neg, p_every_str, p_isarray, p_isarray_and_neg, p_isarray_neg, p_isarray_or, p_isfinite, p_isfinite_f, p_isfinite_neg, p_isfinite_or, p_isinteger, p_isinteger_neg, p_isinteger_or, p_narrow_alias, p_narrow_loop, p_narrow_optional, p_narrow_param_mutated, p_narrow_reassign, p_narrow_recursive, p_trunc_shadow, p_typeof_bigint, p_typeof_boolean, p_typeof_string, p_typeof_two, p_while_narrow].map((p) => p()).join('\n');
}
