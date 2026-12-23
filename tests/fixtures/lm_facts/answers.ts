// J105-LM8 (answers): written from the unit's probes; the answer beside it is Node's.
const S = (v: any): string => JSON.stringify(v, (_k, x) => x === undefined ? 'U' : typeof x === 'bigint' ? `${x}n` : x) ?? 'UU';
const T = (f: () => any): string => { try { return S(f()); } catch (e: any) { return `${e.name}: ${e.message}`; } };
const F = Object.freeze(['a', 'b']);
function p_add_widen(): string {
const s = new Set<any>(); s.add('a'); s.add(1); let o = ''; for (const v of s) o += v + 1; return o;
}
function p_at_out(): string {
const xs = ['a']; return S([xs.at(3) === undefined, xs.at(-1) + '1', typeof xs.at(3)]);
}
function p_concat_mixed(): string {
const xs: any[] = ['a']; const y = xs.concat([1], 2, 'b'); return S([y.map((v) => v + 1), y.length]);
}
function p_delete_set(): string {
const s = new Set([1]); const a = s.delete(1); const b = s.delete(1); return S([a, b, typeof a, a === true]);
}
function p_find_miss(): string {
const xs = [1, 2]; const a = xs.find((x) => x > 5); return S([a === undefined, typeof a, a ?? 0]);
}
function p_get_alias_write(): string {
const m = new Map<string, any>(); m.set('a', 1); const n = m; n.set('a', 'str'); const v = m.get('a'); return S([v + 1, typeof v]);
}
function p_get_closure_write(): string {
const m = new Map<string, any>(); m.set('a', 1); const go = () => { m.set('a', 'q'); }; go(); const v = m.get('a'); return S([v + 1, typeof v]);
}
function p_get_escape_write(): string {
const w = (x: any) => { x.set('a', 'str'); }; const m = new Map<string, any>(); m.set('a', 1); w(m); const v = m.get('a'); return S([v + 1, typeof v]);
}
function p_get_hit(): string {
const m = new Map<string, number>(); m.set('a', 1); m.set('b', 2.5); const v = m.get('a'); return S([v! + 1, v === undefined, typeof v, m.get('z') === undefined, m.get('z') ?? 5]);
}
function p_get_loop_widen(): string {
const m = new Map<string, any>(); let s = ''; for (let i = 0; i < 3; i++) { const v = m.get('k'); s += typeof v + (v === undefined ? '!' : v + 1); m.set('k', i === 0 ? 1 : 'str'); } return s;
}
function p_get_null_value(): string {
const m = new Map<string, any>(); m.set('a', null); m.set('b', 'x'); const v = m.get('a'); return S([v === null, v === undefined, typeof v, v ?? 'd', v == null]);
}
function p_get_reassign(): string {
let m: any = new Map<string, any>(); m.set('a', 1); m = new Map([['a', 'z']]); const v = m.get('a'); return S([v + 1, typeof v]);
}
function p_get_recursion(): string {
const f = (n: number, m: any): any => { if (n === 0) return m.get('a'); const q = new Map<any, any>(); q.set('a', n % 2 ? n : 's'); return f(n - 1, q); }; return S([f(1, null) + 1, f(2, null) + 1, f(3, null) + 1]);
}
function p_get_siblings(): string {
let s = ''; { const m = new Map<string, any>(); m.set('a', 1); s += m.get('a') + 1; } { const m = new Map<string, any>(); m.set('a', 'x'); s += m.get('a') + 1; } return s;
}
function p_get_weakmap(): string {
const k = {}; const m = new WeakMap<any, any>(); m.set(k, 1); const v = m.get(k); return S([v + 1, m.get({}) === undefined]);
}
function p_params_delete(): string {
const q: any = new URLSearchParams('b=1&a=2'); const r = q.delete('a'); return S([typeof r, r === undefined, r ? 1 : 0, r == null, r ?? 'nul', r === false]);
}
function p_params_get(): string {
const q: any = new URLSearchParams('b=1&a=2'); const r = q.get('z'); return S([typeof r, r === undefined, r === null, r ?? 'nul', q.get('a').length]);
}
function p_params_sort(): string {
const q: any = new URLSearchParams('b=1&a=2'); const r = q.sort(); return S([typeof r, r === undefined, r ? 1 : 0, r == null, r ?? 'nul']);
}
function p_params_sort_cmp0(): string {
const q: any = new URLSearchParams('b=1&a=2'); const r = q.sort((a: any, b: any) => a - b); return S([typeof r, r === undefined, r ? 1 : 0, Array.isArray(r), r == null, r ?? 'nul', q.toString()]);
}
function p_params_sort_cmp1(): string {
const q: any = new URLSearchParams('b=1&a=2'); const r = q.sort((a: any, b: any) => b - a); return S([typeof r, r === undefined, r ? 1 : 0, Array.isArray(r), r == null, r ?? 'nul', q.toString()]);
}
function p_params_sort_cmp2(): string {
const q: any = new URLSearchParams('b=1&a=2'); const r = q.sort((a: any, b: any) => a.k - b.k); return S([typeof r, r === undefined, r ? 1 : 0, Array.isArray(r), r == null, r ?? 'nul', q.toString()]);
}
function p_params_sort_cmp3(): string {
const q: any = new URLSearchParams('b=1&a=2'); const r = q.sort((a: any, b: any) => a.k - b.k || a.j - b.j); return S([typeof r, r === undefined, r ? 1 : 0, Array.isArray(r), r == null, r ?? 'nul', q.toString()]);
}
function p_params_sort_cmp4(): string {
const q: any = new URLSearchParams('b=1&a=2'); const r = q.sort((a: any, b: any) => (a < b ? -1 : 1)); return S([typeof r, r === undefined, r ? 1 : 0, Array.isArray(r), r == null, r ?? 'nul', q.toString()]);
}
function p_pop_empty(): string {
const xs: string[] = ['a']; const a = xs.pop(); const b = xs.pop(); return S([a + '1', b === undefined, typeof b, b ?? 'd']);
}
function p_push_widen(): string {
const xs: any[] = []; for (let i = 0; i < 3; i++) { if (i > 0) { const v = xs[0]; xs.push(v + 1); } else xs.push('s'); } return S(xs);
}
function p_reverse_any(): string {
const xs: any[] = [1, 's']; const y = xs.reverse(); return S([y[0] + 1, y === xs, y.length]);
}
function p_shift_empty(): string {
const xs: number[] = [1]; const a = xs.shift(); const b = xs.shift(); return S([a! + 1, b === undefined, typeof b]);
}
function p_slice_alias_mutate(): string {
const xs: any[] = ['a', 'b']; const z = xs; z[0] = 5; const y = xs.slice(0, 1); return S([y[0] + 1, y.join('')]);
}
function p_slice_elem(): string {
const xs = ['a', 'b', 'c']; const y = xs.slice(1); y.push('z'); return S([y.join('+'), xs.join('+'), y.length, y[0] + 1]);
}
function p_slice_elem_late_widen(): string {
const xs: any[] = ['a']; const y = xs.slice(); xs.push(3); const z = xs.slice(); return S([y.map((v) => v + 1), z.map((v) => v + 1)]);
}
function p_slice_empty(): string {
const xs: string[] = []; const y = xs.slice(1); return S([y.length, y.join(','), y[0] === undefined, y]);
}
function p_slice_frozen(): string {
const xs = Object.freeze(['a', 'b']); const y: any = xs.slice(0); y.push('c'); return S([y.join(''), xs.length, Object.isFrozen(y)]);
}
function p_slice_frozen_module(): string {
const y: any[] = F.slice(1) as any[]; y[0] = 1; const q = F.slice(1); return S([y[0] + 1, q[0] + 1, F.length]);
}
function p_slice_loop(): string {
let xs: any[] = ['a']; let o = ''; for (let i = 0; i < 3; i++) { const y = xs.slice(0); o += y.map((v) => v + 1).join('|') + ';'; xs = [...y, i]; } return o;
}
function p_slice_match(): string {
const m = /(a)(b)?/.exec('xa')!; const y = m.slice(1); return S([y.length, y[0] + 1, y[1] === undefined, typeof y[1], (y as any).index === undefined]);
}
function p_slice_string(): string {
const s: any = 'h\u00e9llo'; const y = s.slice(1, 3); return S([y.length, y + 1, typeof y, Array.isArray(y)]);
}
function p_slice_then_push_other(): string {
const xs: any[] = [1, 2]; const y = xs.slice(); y.push('s'); let o = ''; for (const v of y) { o += v + 1 + ','; } return o + xs.length;
}
function p_sort_alias_widen(): string {
const xs: any[] = [2, 1]; const y = xs.sort((a, b) => a - b); xs.push('s'); return S([y[2] + 1, y.length, y.map((v) => v + 1)]);
}
function p_sort_chain(): string {
const xs = ['b', 'a']; return S([xs.sort().map((x) => x + 1), xs.slice().sort((a, b) => (a < b ? 1 : -1)).join('')]);
}
function p_sort_cmp_mutates(): string {
const xs: any[] = [2, 1, 3]; let n = 0; const y = xs.sort((a, b) => { n++; return a - b; }); y[0] = 'q'; return S([xs[0] + 1, n > 0]);
}
function p_sort_frozen(): string {
const xs: any = Object.freeze([2, 1]); return T(() => xs.sort());
}
function p_sort_match(): string {
const m: any = 'b1a2'.match(/[a-z]/g); const y = m.sort(); return S([y.join(''), y === m, y[0] + 1]);
}
function p_sort_same(): string {
const xs = [3, 1, 2]; const y = xs.sort(); y.push(9); return S([xs.length, y === xs, y[0] + 1]);
}
function p_sort_siblings(): string {
let o = ''; { const x = [2, 1]; o += x.sort()[0] + 1; } { const x = ['b', 'a']; o += x.sort()[0] + 1; } return o;
}
function p_split_anysep(): string {
const g = (x: any) => `${1}a,b`.split(x); return S([g(',').length, g(1).length, g({ toString: () => ',' }).length]);
}
function p_split_empty(): string {
const s = `${'\u{1F604}'}a`; const y = s.split(''); return S([y.length, y.map((c) => c.length)]);
}
function p_split_len(): string {
const s = `${1}a,b`; let c = 0; for (let i = 0; i < s.split(',').length; i++) c += i + 1; return S([c, s.split(',').length]);
}
function p_split_limit(): string {
const s = `${1}a,b`; const y = s.split(',', 1); y.push('k'); return S([y.length, y[0] + 1]);
}
function p_split_mutate(): string {
const s = `${1}a,b`; const y: any[] = s.split(','); y.push(5); y[0] = 6; return S([y[0] + 1, y[2] + 1, y.length]);
}
function p_split_regex_group(): string {
const s = `${1}a1b`; const y: any[] = s.split(/(x)?a/); return S([y.length, y[1] === undefined, typeof y[1]]);
}
function p_split_str(): string {
const s = `${1}a,b`; const y = s.split(','); return S([y.length, y[0] + 1, y.join('/'), typeof y[1], y[9] === undefined]);
}
function p_split_undef(): string {
const s = `${1}a,b`; const u: any = undefined; const y = s.split(u); return S([y.length, y[0] + 1]);
}
export function probe(): string {
  return [p_add_widen, p_at_out, p_concat_mixed, p_delete_set, p_find_miss, p_get_alias_write, p_get_closure_write, p_get_escape_write, p_get_hit, p_get_loop_widen, p_get_null_value, p_get_reassign, p_get_recursion, p_get_siblings, p_get_weakmap, p_params_delete, p_params_get, p_params_sort, p_params_sort_cmp0, p_params_sort_cmp1, p_params_sort_cmp2, p_params_sort_cmp3, p_params_sort_cmp4, p_pop_empty, p_push_widen, p_reverse_any, p_shift_empty, p_slice_alias_mutate, p_slice_elem, p_slice_elem_late_widen, p_slice_empty, p_slice_frozen, p_slice_frozen_module, p_slice_loop, p_slice_match, p_slice_string, p_slice_then_push_other, p_sort_alias_widen, p_sort_chain, p_sort_cmp_mutates, p_sort_frozen, p_sort_match, p_sort_same, p_sort_siblings, p_split_anysep, p_split_empty, p_split_len, p_split_limit, p_split_mutate, p_split_regex_group, p_split_str, p_split_undef].map((p) => p()).join('\n');
}
