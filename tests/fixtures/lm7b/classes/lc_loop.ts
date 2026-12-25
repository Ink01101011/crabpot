function run(): any { const out: any[] = []; { class C { static m() { return 'a'; } v = 1; } out.push(C.m(), new C().v); } for (const C of [{ m: () => 'obj' }] as any[]) { out.push(C.m()); } return out; }
export function probe(): string {
  return JSON.stringify(run());
}
