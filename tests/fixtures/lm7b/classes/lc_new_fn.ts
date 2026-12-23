function run(): any { const out: any[] = []; { class C { v = 1; } out.push(new C().v); } { const C: any = function (this: any) { this.v = 'fn'; }; out.push(new C().v); } return out; }
export function probe(): string {
  return JSON.stringify(run());
}
