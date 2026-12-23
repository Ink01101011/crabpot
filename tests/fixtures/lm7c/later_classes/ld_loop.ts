function go(r: any): any { return r.hit(1, 2); }
function run(): any { const out: any[] = []; for (const w of ['a', 'b']) { class K { hit(x: any) { return w + x; } } out.push(go(new K())); } return out; }
export function probe(): string {
  return JSON.stringify(run());
}
