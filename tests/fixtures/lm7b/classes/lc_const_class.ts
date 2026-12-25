function run(): any { const out: any[] = []; { const C = class { static m() { return 'a'; } v = 1; }; out.push(C.m(), new C().v); } { const C: any = { m: () => 'obj' }; out.push(C.m()); } for (const C of [{ m: () => 'lp' }]) out.push(C.m()); const f = (C: any) => C.m(); out.push(f({ m: () => 'arg' })); return out; }
export function probe(): string {
  return JSON.stringify(run());
}
