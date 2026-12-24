// J105-LMR6 B1: `v instanceof C` is true of `null` where `C` has its own `Symbol.hasInstance`.
import { Map } from './own.ts';

const C: any = { [Symbol.hasInstance]: () => true };
const ns: any = { C };
class Plain {}
class Child extends Plain {}

let ran = 0;
const act = (): any => { ran++; return 1; };
const told = (f: () => any): any => {
  ran = 0;
  try { return [f(), ran]; } catch (e) { return [(e as Error).name, ran]; }
};

function branch(v: any): any { if (v instanceof C) return v.concat(act()); return 'no'; }
function guard(v: any): any { if (!(v instanceof C)) return 'no'; return v.includes(act()); }
function chained(v: any): any { return v instanceof C && v.call(act()); }
function ternary(v: any): any { return v instanceof C ? v.then(act()) : 'no'; }
function member(v: any): any { if (v instanceof ns.C) return v.concat(act()); return 'no'; }
function imported(v: any): any { if (v instanceof Map) return v.concat(act()); return 'no'; }
function parameter(v: any, Set: any): any { if (v instanceof Set) return v.concat(act()); return 'no'; }
function local(v: any): any {
  const Array: any = { [Symbol.hasInstance]: () => true };
  if (v instanceof Array) return v.concat(act());
  return 'no';
}
function walk(vs: any[]): any {
  const out: any[] = [];
  for (const v of vs) {
    try {
      while (v instanceof C) { out.push(v.concat(act())); break; }
    } catch (e) { out.push([(e as Error).name, ran]); }
  }
  return out;
}
function again(v: any, n: number): any {
  if (v instanceof C) return n ? [again(v, n - 1), v.concat(act())] : v.concat(act());
  return 'no';
}
function plain(v: any): any {
  if (v instanceof Array) return v.concat(act());
  if (v instanceof Child) return 'child';
  if (v instanceof Plain) return 'plain';
  return 'no';
}

export function probe(): string {
  const out: any[] = [];
  for (const v of [null, undefined, [7]] as any[]) {
    for (const f of [branch, guard, member, imported, local, plain]) out.push(told(() => f(v)));
    out.push(told(() => parameter(v, C)), told(() => again(v, 2)));
  }
  for (const v of [null, undefined] as any[]) out.push(told(() => chained(v)), told(() => ternary(v)));
  out.push(told(() => walk([null, [1], undefined, [2]])), plain(new Child()), plain(new Plain()));
  return JSON.stringify(out);
}
