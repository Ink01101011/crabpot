class C { static s = 1; static m() { return 'Cm'; } v = 1; }
function run(): any { const out: any[] = [new C().v]; { class C { static s = 5; static m() { return 'in'; } v = 7; } out.push(C.s, C.m(), new C().v); } out.push(C.s, C.m(), new C().v); return out; }
export function probe(): string {
  return JSON.stringify(run());
}
