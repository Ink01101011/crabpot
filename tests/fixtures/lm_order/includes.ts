// J105-LMF2: fast forms keep JS's evaluation order (includes); each line of `probe()` is one program.
let xs2: string[] = ['a'];
function swap2(): string { xs2 = ['b']; return 'b'; }
function includes_reassign_recv(): any {
  let xs: string[] = ['a']; const f = (): string => { xs = ['b']; return 'b'; };
  return [xs.includes(f()), xs];
}
function includes_reassign_recv2(): any {
  let xs: string[] = ['a', 'b']; const f = (): string => { xs = []; return 'b'; };
  return xs.includes(f());
}
function includes_module_recv(): any {
  return [xs2.includes(swap2()), xs2.includes('b')];
}
function includes_arg_mutates(): any {
  const xs: string[] = ['a']; const f = (): string => { xs.push('b'); return 'b'; };
  return xs.includes(f());
}
function inc_arg_pure_recv_ternary(): any {
  let k: string = 'a'; const g = (): string => { k = 'b'; return 'b'; }; const r = [g()].includes(k); return [r, k];
}
function inc_concat_recv(): any {
  let k: string = 'a'; const xs = ['q']; const g = (): string => { k = 'b'; return 'b'; }; return xs.concat([g()]).includes(k);
}
function inc_filter_recv(): any {
  let n: string = ''; const xs = ['a', 'b']; const r = xs.filter((x) => { n = 'b'; return x === 'b'; }).includes(n); return r;
}
function inc_let_recv(): any {
  let xs = ['a']; const old = xs; const r = xs.includes((xs = ['b'], 'b')); return [r, old, xs];
}
function inc_let_tmpl(): any {
  let xs = 'a,b'.split(','); const f = (): string => { xs = 'c'.split(','); return 'c'; }; return xs.includes(`${f()}`);
}
function inc_const_recv_call(): any {
  const xs = ['a', 'b']; const f = (): string => { xs.push('c'); return 'c'; }; return [xs.includes(f()), xs.includes(`${f()}`)];
}
function inc_both_names(): any {
  let xs = 'a,b'.split(','); let k = 'a'; k += ''; xs = 'q,a'.split(','); return [xs.includes(k), xs.includes('b')];
}
function inc_param_never_assigned(): any {
  const f = (s: string, k: string): any => { const xs = s.split(','); return [xs.includes(`${k}`), s.split(k).includes('')]; }; return f('a,b', 'b');
}
function inc_param_assigned(): any {
  const f = (s: string, k: string): any => { const g = (): string[] => { k = 'z'; return s.split(','); }; const key = `${k}`; let m = key; const h = (): string[] => { m = 'z'; return s.split(','); }; return [h().includes(m), g().includes(`${k}`)]; }; return f('a,z', 'b');
}
function inc_recv_throws(): any {
  let k = 'a'; const log: any[] = []; const xs: any = null; let r = ''; try { r = String(`${xs.y}`.split(',').includes(`${log.push(1)}`)); } catch (e) { r = (e as Error).name; } return [r, log];
}
function inc_loop_reassign(): any {
  const out: any[] = []; for (const w of ['b', 'c']) { let k: string = 'a'; const g = (): string => { k = w; return w; }; out.push([g()].includes(k)); } return out;
}
function nan_includes(): any {
  const xs: any[] = [NaN, 'a', 1]; const k = `${'a'}`; return [xs.includes(k), xs.includes(NaN), ['x', 'y'].includes(k), [k].includes(k)];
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
    run('includes_reassign_recv', includes_reassign_recv),
    run('includes_reassign_recv2', includes_reassign_recv2),
    run('includes_module_recv', includes_module_recv),
    run('includes_arg_mutates', includes_arg_mutates),
    run('inc_arg_pure_recv_ternary', inc_arg_pure_recv_ternary),
    run('inc_concat_recv', inc_concat_recv),
    run('inc_filter_recv', inc_filter_recv),
    run('inc_let_recv', inc_let_recv),
    run('inc_let_tmpl', inc_let_tmpl),
    run('inc_const_recv_call', inc_const_recv_call),
    run('inc_both_names', inc_both_names),
    run('inc_param_never_assigned', inc_param_never_assigned),
    run('inc_param_assigned', inc_param_assigned),
    run('inc_recv_throws', inc_recv_throws),
    run('inc_loop_reassign', inc_loop_reassign),
    run('nan_includes', nan_includes),
  ].join('\n');
}
