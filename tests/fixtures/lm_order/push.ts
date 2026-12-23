// J105-LMF2: fast forms keep JS's evaluation order (push); each line of `probe()` is one program.
let xs8: string[] = ['a']; const first = xs8;
function swap8(): string { xs8 = ['z']; return 'b'; }
const REG27: any[] = []; function mk(i: number): any { if (i === 2) Object.freeze(REG27); return i; }
function push_freeze_in_arg(): any {
  const xs: number[] = [1]; let r = 'no';
  try { xs.push((Object.freeze(xs), 2)); } catch (e) { r = (e as Error).name; }
  return [xs, r];
}
function push_freeze_in_fn(): any {
  const xs: number[] = [1]; let r = 'no'; const f = (): number => { Object.freeze(xs); return 2; };
  try { xs.push(f()); } catch (e) { r = (e as Error).name; }
  return [xs, r];
}
function push_many_freeze_in_fn(): any {
  const xs: number[] = [1]; let r = 'no'; const f = (): number => { Object.freeze(xs); return 2; };
  try { xs.push(f(), 3); } catch (e) { r = (e as Error).name; }
  return [xs, r];
}
function push_frozen_arg_effect(): any {
  const log: string[] = []; const xs: number[] = [1]; Object.freeze(xs); let r = 'no';
  const f = (): number => { log.push('arg'); return 2; };
  try { xs.push(f()); } catch (e) { r = (e as Error).name; }
  return [xs, r, log];
}
function push_frozen_arg_throws(): any {
  const xs: number[] = [1]; Object.freeze(xs); let r = 'no';
  const f = (): number => { throw new RangeError('x'); };
  try { xs.push(f()); } catch (e) { r = (e as Error).name; }
  return [xs, r];
}
function push_reassign_recv(): any {
  let xs: number[] = [1]; const old = xs;
  const f = (): number => { xs = [9]; return 2; };
  xs.push(f()); return [xs, old];
}
function push_many_reassign_recv(): any {
  let xs: number[] = [1]; const old = xs;
  const f = (): number => { xs = [9]; return 2; };
  xs.push(f(), 5); return [xs, old];
}
function push_many_length_args(): any {
  const xs: number[] = [1]; xs.push(xs.length, xs.length, xs.pop() as number); return xs;
}
function push_module_recv(): any {
  xs8.push(swap8()); return [xs8, first];
}
function push_loop_freeze(): any {
  const out: any[] = []; for (const z of [[1], [2]]) { const f = (): number => { Object.freeze(z); return 9; }; try { z.push(f()); out.push('ok'); } catch (e) { out.push((e as Error).name); } out.push(z.length); } return out;
}
function push_loop_unproven(): any {
  const g = (xs: any, f: any): any => { let r = 'no'; for (let i = 0; i < 2; i++) { try { xs.push(f()); } catch (e) { r = (e as Error).name; } } return [r, xs]; };
  const a: any = [1]; return g(a, () => { Object.freeze(a); return 2; });
}
function push_loop_unproven_frozen_effect(): any {
  const log: any[] = []; const g = (xs: any, f: any): any => { let r = 'no'; for (let i = 0; i < 2; i++) { try { xs.push(f(i)); } catch (e) { r = (e as Error).name + (e as Error).message; } } return [r, xs, log]; };
  return g(Object.freeze([1]), (i: number) => { log.push(i); return 2; });
}
function push_loop_unproven_reassign(): any {
  let xs: any = [1]; const old = xs; const f = (): any => { xs = [9]; return 2; }; for (let i = 0; i < 2; i++) { xs.push(f()); } return [xs, old];
}
function push_recursion(): any {
  const log: any[] = []; const rec = (n: number): number => { const xs: number[] = [n]; if (n > 0) xs.push(rec(n - 1)); log.push(xs); return xs.length; }; rec(4); return log;
}
function push_recursion_same(): any {
  const xs: any[] = ['s']; const rec = (n: number): number => { if (n > 0) xs.push(rec(n - 1)); return n; }; rec(4); xs.push(rec(2)); return xs;
}
function push_sibling_blocks(): any {
  const log: any[] = []; { const xs: number[] = [1]; xs.push(log.push('a')); log.push(xs); } { const xs: number[] = [2]; xs.push(log.push('b')); log.push(xs); } return log;
}
function push_second_ref(): any {
  const xs: number[] = [1]; const ys = xs; xs.push(ys.push(7)); ys.push(xs.pop() as number); return [xs, ys === xs, xs.length];
}
function push_member_getter(): any {
  const xs: number[] = [1]; const o = { get v(): number { Object.freeze(xs); return 3; } }; let r = 'no'; try { xs.push(o.v); } catch (e) { r = (e as Error).name; } return [xs, r];
}
function push_member_null(): any {
  const xs: number[] = [1]; Object.freeze(xs); const o: any = null; let r = 'no'; try { xs.push(o.v); } catch (e) { r = (e as Error).message; } return [xs, r];
}
function push_tostring_effect(): any {
  const xs: string[] = ['a']; const o: any = { toString() { Object.freeze(xs); return 'q'; } }; let r = 'no'; try { xs.push(`${o}!`); } catch (e) { r = (e as Error).name; } return [xs, r];
}
function push_literal_with_call(): any {
  const xs: any[] = ['a']; const f = (): any => { Object.freeze(xs); return 1; }; let r = 'no'; try { xs.push([f()]); } catch (e) { r = (e as Error).name; } let q = 'no'; const ys: any[] = []; const h = (): any => { Object.freeze(ys); return 1; }; try { ys.push({ a: h() }); } catch (e) { q = (e as Error).name; } return [xs, r, ys, q];
}
function push_ternary_call(): any {
  const xs: any[] = ['a']; const f = (): any => { Object.freeze(xs); return 1; }; let r = 'no'; try { xs.push(xs.length ? f() : 0); } catch (e) { r = (e as Error).name; } return [xs, r];
}
function push_many_effects(): any {
  const log: any[] = []; const xs: any[] = Object.freeze(['a']) as any; const f = (i: number): any => { log.push(i); return i; }; let r = 'no'; try { xs.push(f(1), f(2)); } catch (e) { r = (e as Error).name; } return [xs, r, log];
}
function push_many_frozen_mid(): any {
  const xs: any[] = ['a']; const f = (i: number): any => { if (i === 2) Object.freeze(xs); return i; }; let r = 'no'; try { xs.push(f(1), f(2), 3); } catch (e) { r = (e as Error).name; } return [xs, r];
}
function push_let_recv_self(): any {
  let xs = 'a,b'.split(','); const old = xs; xs.push((xs = ['n'], 'z')); return [xs, old];
}
function push_quiet_forms(): any {
  const a = 1, b = 'x'; const xs: any[] = []; xs.push(a); xs.push(b); xs.push([a, b]); xs.push({ a, b }); xs.push(-a); xs.push(null); xs.push(undefined); xs.push([[a], { k: [b] }]); xs.push('q); z'); xs.push([a + 1, `${b}`]); xs.push(() => a); Object.freeze(xs); let r = ''; try { xs.push({ a: [b] }); } catch (e) { r = (e as Error).message; } return [xs.length, xs, r];
}
function push_bigint_mix(): any {
  const xs: any[] = [1]; Object.freeze(xs); const a: any = 1n, b: any = 2; let r = 'no'; try { xs.push(a + b); } catch (e) { r = (e as Error).message; } return [r];
}
function push_module_const(): any {
  let r = 'no'; try { for (let i = 0; i < 4; i++) REG27.push(mk(i)); } catch (e) { r = (e as Error).name; } return [REG27, r];
}
function push_float(): any {
  const xs: any[] = []; const f = (n: number): number => { if (n > 1) Object.freeze(xs); return n * 0.5; }; let r = 'no'; try { for (let i = 0; i < 4; i++) xs.push(f(i) + 0.5); } catch (e) { r = (e as Error).name; } return [xs, r];
}
function push_callback_body(): any {
  const xs: any[] = []; const f = (v: any): any => { if (v === 2) Object.freeze(xs); return v; }; let r = 'no'; try { [1, 2, 3].forEach((v) => { xs.push(f(v)); }); } catch (e) { r = (e as Error).name; } return [xs, r];
}
function push_tdz(): any {
  const xs: any[] = [1]; Object.freeze(xs); let r = 'no'; try { xs.push(z); } catch (e) { r = (e as Error).name; } const z = 5; return [r, z];
}
function tdz_push_plain(): any {
  const xs: any[] = [1]; let r = 'no'; try { xs.push(z); } catch (e) { r = (e as Error).name + (e as Error).message; } const z = 5; return [r, z, xs];
}
function tdz_push_many(): any {
  const xs: any[] = [1]; const log: any[] = []; Object.freeze(xs); let r = 'no'; try { xs.push(log.push(1), z); } catch (e) { r = (e as Error).name; } let z = 5; return [r, z, log];
}
function tdz_push_var(): any {
  const xs: any[] = [1]; xs.push(z); var z = 5; return [xs.length, z];
}
function tdz_push_loop(): any {
  const xs: any[] = []; const out: any[] = []; for (let i = 0; i < 2; i++) { try { xs.push(k); } catch (e) { out.push((e as Error).name); } const k = i; xs.push(k); } return [xs, out];
}
function tdz_push_closure(): any {
  const xs: any[] = []; const f = (): any => { xs.push(z); return xs; }; const z = 5; return f();
}
function tdz_push_siblings(): any {
  const xs: any[] = []; { const a = 1; xs.push(a); } { const a = 2; xs.push(a); } { try { xs.push(a); } catch (e) { xs.push((e as Error).name); } const a = 3; xs.push(a); } return xs;
}
function tdz_push_class(): any {
  const xs: any[] = []; try { xs.push(K); } catch (e) { xs.push((e as Error).name); } class K {} xs.push(typeof K); return xs;
}
function tdz_push_fn_hoisted(): any {
  const xs: any[] = []; xs.push(typeof h, h); function h(): number { return 1; } return [xs[0], xs[1]()];
}
function tdz_push_destructured(): any {
  const xs: any[] = []; try { xs.push(b); } catch (e) { xs.push((e as Error).name); } const { a, b } = { a: 1, b: 2 }; xs.push(a, b); return xs;
}
function tdz_push_recursion(): any {
  const f = (n: number): any => { const xs: any[] = []; if (n > 0) xs.push(f(n - 1)); try { xs.push(q); } catch (e) { xs.push((e as Error).name); } const q = n; xs.push(q); return xs; }; return f(2);
}
function push_op_valueof(): any {
  const out: any[] = []; const o: any = { valueOf() { Object.freeze(out); return 1; } }; try { out.push(o + 1); } catch (e) { return [(e as Error).name, out.length]; } return out.length;
}
function push_op_lt_valueof(): any {
  const out: any[] = []; const o: any = { valueOf() { Object.freeze(out); return 1; } }; try { out.push(o < 2, 5); } catch (e) { return [(e as Error).name, out.length]; } return out.length;
}
function callback_push_string(): any {
  const out: any[] = []; const o: any = { toString() { Object.freeze(out); return 'x'; } }; try { out.push([o].map(String)); } catch (e) { return [(e as Error).name, out.length]; } return out.length;
}
function push_default_param(): any {
  const f = (xs: any[], v: any = (Object.freeze(xs), 1)): any => { try { xs.push(v); } catch (e) { return (e as Error).name; } return xs.length; }; return [f([], 2), f([])];
}
function push_two_blocks_same_name(): any {
  const all: any[] = []; { const xs: any[] = []; xs.push([1].concat([2])); all.push(xs.length); } { const xs: any[] = []; xs.push('q'.repeat(2), xs.length); all.push(xs); } return all;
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
    run('push_freeze_in_arg', push_freeze_in_arg),
    run('push_freeze_in_fn', push_freeze_in_fn),
    run('push_many_freeze_in_fn', push_many_freeze_in_fn),
    run('push_frozen_arg_effect', push_frozen_arg_effect),
    run('push_frozen_arg_throws', push_frozen_arg_throws),
    run('push_reassign_recv', push_reassign_recv),
    run('push_many_reassign_recv', push_many_reassign_recv),
    run('push_many_length_args', push_many_length_args),
    run('push_module_recv', push_module_recv),
    run('push_loop_freeze', push_loop_freeze),
    run('push_loop_unproven', push_loop_unproven),
    run('push_loop_unproven_frozen_effect', push_loop_unproven_frozen_effect),
    run('push_loop_unproven_reassign', push_loop_unproven_reassign),
    run('push_recursion', push_recursion),
    run('push_recursion_same', push_recursion_same),
    run('push_sibling_blocks', push_sibling_blocks),
    run('push_second_ref', push_second_ref),
    run('push_member_getter', push_member_getter),
    run('push_member_null', push_member_null),
    run('push_tostring_effect', push_tostring_effect),
    run('push_literal_with_call', push_literal_with_call),
    run('push_ternary_call', push_ternary_call),
    run('push_many_effects', push_many_effects),
    run('push_many_frozen_mid', push_many_frozen_mid),
    run('push_let_recv_self', push_let_recv_self),
    run('push_quiet_forms', push_quiet_forms),
    run('push_bigint_mix', push_bigint_mix),
    run('push_module_const', push_module_const),
    run('push_float', push_float),
    run('push_callback_body', push_callback_body),
    run('push_tdz', push_tdz),
    run('tdz_push_plain', tdz_push_plain),
    run('tdz_push_many', tdz_push_many),
    run('tdz_push_var', tdz_push_var),
    run('tdz_push_loop', tdz_push_loop),
    run('tdz_push_closure', tdz_push_closure),
    run('tdz_push_siblings', tdz_push_siblings),
    run('tdz_push_class', tdz_push_class),
    run('tdz_push_fn_hoisted', tdz_push_fn_hoisted),
    run('tdz_push_destructured', tdz_push_destructured),
    run('tdz_push_recursion', tdz_push_recursion),
    run('push_op_valueof', push_op_valueof),
    run('push_op_lt_valueof', push_op_lt_valueof),
    run('callback_push_string', callback_push_string),
    run('push_default_param', push_default_param),
    run('push_two_blocks_same_name', push_two_blocks_same_name),
  ].join('\n');
}
