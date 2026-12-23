function run(): any { const out: any[] = []; { class C { static m() { return 'a'; } v = 1; } out.push(C.m(), new C().v); } { class C { static m() { return 'b'; } static n() { return 'n'; } v = 2; } out.push(C.m(), C.n(), new C().v); } { const C: any = { m: () => 'obj' }; out.push(C.m()); } return out; }
export function probe(): string {
  return JSON.stringify(run());
}
