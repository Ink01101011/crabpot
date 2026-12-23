function mk(): any { class Z { w = 'z'; } return Z; }
function run(): any { const out: any[] = []; { class C { w = 1; } out.push(new C().w); } { const C = mk(); out.push(new C().w); } for (const C of [mk()]) { out.push(new C().w, new C() instanceof C); } return out; }
export function probe(): string {
  return JSON.stringify(run());
}
