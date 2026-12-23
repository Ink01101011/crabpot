// J105-LMF2: fast forms keep JS's evaluation order (phrases); each line of `probe()` is one program.
const ent2 = (v: any = { d: 1 }): any => Object.entries(v);
const ent3 = (Object: any): any => Object.entries(Object);
function every_param_named_number(): any {
  const xs: any[] = [{ isInteger: (v: any) => false }]; const r = xs.every((Number: any) => Number.isInteger(Number)); let q = ''; try { q = String([1].every((Number: any) => Number.isInteger(Number))); } catch (e) { q = (e as Error).name; } return [r, q];
}
function every_forms(): any {
  const xs: any[] = [1, 2]; const ys: any[] = [[1], [2]]; return [xs.every((x: any, i: any) => Number.isInteger(i)), ys.every(([x]: any) => Number.isInteger(x)), xs.every((...x: any) => Number.isInteger(x)), xs.every((x: any) => Number.isInteger(x)), ys.every(({ length }: any) => Number.isInteger(length))];
}
function entries_alias_default(): any {
  const m = new Map(ent2(undefined)); return [[...m], [...new Map(ent2({ q: 2 }) as any)]];
}
function entries_alias_param_object(): any {
  return [...new Map(ent3({ entries: (x: any) => [['p', 1]] }) as any)];
}
function map_entries_order(): any {
  const log: any[] = []; const f = (): any => { log.push('f'); return { a: 1 }; }; const m = new Map(Object.entries(f()) as any); return [[...m], log];
}
function filled_bad_len_effect(): any {
  const log: any[] = []; const v = (): any => { log.push('v'); return 0; }; let r = ''; try { new Array(-1).fill(v()); } catch (e) { r = (e as Error).name; } return [r, log];
}
function filled_bad_len_var(): any {
  const log: any[] = []; const v = (): any => { log.push('v'); throw new TypeError('t'); }; const out: any[] = []; for (const n of [1.5, -1, 2 ** 32]) { try { new Array(n).fill(v()); } catch (e) { out.push((e as Error).name); } try { Array(n).fill(v()); } catch (e) { out.push((e as Error).name); } } return [out, log];
}
function filled_len_effect(): any {
  let n = 2; const v = (): any => { n = 5; return 'v'; }; return [new Array(n).fill(v()), Array((n = 1, 3)).fill(n), new Array(n).fill(v()).length, new Array('x' as any).fill(v())];
}
function filled_forms(): any {
  const n = 3; return [new Array(n).fill(0), new Array(n).fill([1]), Array(n).fill('a').join(), new Array(n).fill({ k: n }), new Array(2).fill(undefined), new Array(n).fill(null).map((_, i) => i)];
}
function filled_same_ref(): any {
  const f = (): any => ({ q: 1 }); const n = 3; const xs: any[] = new Array(n).fill(f()); xs[0].q = 2; return xs;
}
function isint_getter_index(): any {
  let n = 0; const o: any = { get 0() { n++; return 1; } }; const r = Number.isInteger(o[0]); return [r, n];
}
function isint_getter_changes(): any {
  let n = 0; const o: any = { get 0() { n++; return n === 1 ? 1.5 : 1; } }; const r = Number.isInteger(o[0]); return [r, n];
}
function isint_proxy(): any {
  let n = 0; const o: any = new Proxy([1.5], { get(t: any, k: any) { n++; return t[k]; } }); return [Number.isInteger(o[0]), n];
}
function isint_forms(): any {
  const xs = [1, 1.5, 2 ** 60]; const a: any = 'x'; const r: any[] = [5]; return [Number.isInteger(xs[0]), Number.isInteger(xs[1]), Number.isInteger(xs[2]), Number.isInteger(a), Number.isInteger(r[0]), Number.isInteger(r[3]), Number.isInteger(a[0])];
}
function isfinite_effect(): any {
  let n = 0; const f = (): any => { n++; return 1; }; return [Number.isFinite(f()), Number.isInteger(f()), Math.trunc(f()), Number.isFinite((n += 1)), n];
}
function hasown_effects(): any {
  const log: any[] = []; const o = (): any => { log.push('o'); return { a: 1 }; }; const k = (): any => { log.push('k'); return 'a'; }; return [Object.hasOwn(o(), k()), Object.prototype.hasOwnProperty.call(o(), k()), Object.hasOwn(o(), 'a'), log];
}
function split_len_effects(): any {
  const log: any[] = []; const s = (): string => { log.push('s'); return 'a,b'; }; const p = (): string => { log.push('p'); return ','; }; return [s().split(p()).length, 'a,b,c'.split(',', 2).length, log];
}
function starts_order(): any {
  let s = `${'abc'}`; const f = (): any => { s = 'xyz'; return 0; }; return [s.startsWith('a'), s.startsWith('a', f()), s, s.startsWith('x'), s.endsWith('z')];
}
function codepoint_effect(): any {
  let s = `${'😀b'}`; const f = (): string => { s = 'zz'; return s; }; return [s.codePointAt(0), f().codePointAt(0), s.codePointAt(0), [...'a😀'].map((c) => c.codePointAt(0))];
}
function strip_effect(): any {
  const f = (): string => '  a '; return [f().replace(/^[ ]+/, ''), f().replace(/[ ]+$/, ''), f().replace(/^[ ]+|[ ]+$/g, ''), f().replace(/ /, '')];
}
function slice_view(): any {
  const s = `${'a😀bc'}`; const log: any[] = []; const f = (i: number): number => { log.push(i); return i; }; let n = 0; for (let i = 0; i < s.length; i++) { n += s.charCodeAt(i); } return [n, s.slice(f(1), f(3)).length, s.indexOf('b', f(2)), log, s.slice(f(-2))];
}
function slice_order(): any {
  let s = `${'abcdef'}`; const f = (): number => { s = 'zzzzzz'; return 1; }; return [s.slice(f(), 3), s, s.indexOf('z', f()), `${s}`.indexOf((s = 'q'))];
}
function join_order(): any {
  let xs = 'a,b'.split(','); const f = (): string => { xs = ['z']; return '-'; }; return [xs.join(f()), xs, xs.join()];
}
function str_includes_order(): any {
  let s = `${'abc'}`; const f = (): string => { s = 'zzz'; return `${'b'}`; }; return [s.includes(f()), s, s.indexOf(f())];
}
function len_effect(): any {
  let n = 0; const f = (): number[] => { n++; return [1, 2]; }; return [f().length, `${f().length}`.length, n];
}
function max_order(): any {
  const log: any[] = []; const f = (n: any): any => { log.push(n); return n; }; const xs = [1, 5]; return [Math.max(f(2), ...xs, f(3)), Math.min(...xs, f(0)), log];
}
function define_data_order(): any {
  const log: any[] = []; const f = (n: any): any => { log.push(n); return n; }; const o: any = {}; Object.defineProperty((f(0), o), 'k', { value: f(1), writable: true, enumerable: true, configurable: true }); return [o, log];
}
function array_holey_order(): any {
  const log: any[] = []; const f = (n: any): any => { log.push(n); return n; }; return [new Array(f(2)).length, Array(f(3)).length, log];
}
function date_iso_effects(): any {
  const log: any[] = []; const f = (): any => { log.push('f'); return 0; }; return [new Date(f()).toISOString(), new Date(f()).getUTCFullYear(), log];
}
function args_slice_effect(): any {
  const g = function (this: any, a: any, b: any): any { return Array.prototype.slice.call(arguments, 1); }; return g(1, 2);
}
function isint_elem_loop(): any {
  const out: any[] = []; for (const r of [[1], [1.5], ['a'], []] as any[]) { if (Number.isInteger(r[0])) out.push(r[0]); else out.push('no'); } return out;
}
function isint_elem_nested_closure(): any {
  const f = (r: any): any => { const g = (): any => Number.isInteger(r[1]); return [g(), Number.isInteger(r[0]) && Number.isInteger(r[1])]; }; return [f([1, 2]), f([1, 'a'])];
}
function isint_elem_while(): any {
  let i = 0; const r: any[] = [1]; while (Number.isInteger(r[0]) && i < 3) { i++; r[0] = i < 2 ? i : 'x'; } return [i, r];
}
function entries_self_named(): any {
  const e = function Object(v: any): any { return new Map([['mine', v]] as any); }; return [...e(1)];
}
function run(name: string, f: () => any): string {
  try {
    return name + ' ' + JSON.stringify(f());
  } catch (e) {
    return name + ' throw ' + (e as Error).name + ': ' + (e as Error).message;
  }
}
export function probe(): string {
  return [
    run('every_param_named_number', every_param_named_number),
    run('every_forms', every_forms),
    run('entries_alias_default', entries_alias_default),
    run('entries_alias_param_object', entries_alias_param_object),
    run('map_entries_order', map_entries_order),
    run('filled_bad_len_effect', filled_bad_len_effect),
    run('filled_bad_len_var', filled_bad_len_var),
    run('filled_len_effect', filled_len_effect),
    run('filled_forms', filled_forms),
    run('filled_same_ref', filled_same_ref),
    run('isint_getter_index', isint_getter_index),
    run('isint_getter_changes', isint_getter_changes),
    run('isint_proxy', isint_proxy),
    run('isint_forms', isint_forms),
    run('isfinite_effect', isfinite_effect),
    run('hasown_effects', hasown_effects),
    run('split_len_effects', split_len_effects),
    run('starts_order', starts_order),
    run('codepoint_effect', codepoint_effect),
    run('strip_effect', strip_effect),
    run('slice_view', slice_view),
    run('slice_order', slice_order),
    run('join_order', join_order),
    run('str_includes_order', str_includes_order),
    run('len_effect', len_effect),
    run('max_order', max_order),
    run('define_data_order', define_data_order),
    run('array_holey_order', array_holey_order),
    run('date_iso_effects', date_iso_effects),
    run('args_slice_effect', args_slice_effect),
    run('isint_elem_loop', isint_elem_loop),
    run('isint_elem_nested_closure', isint_elem_nested_closure),
    run('isint_elem_while', isint_elem_while),
    run('entries_self_named', entries_self_named),
  ].join('\n');
}
