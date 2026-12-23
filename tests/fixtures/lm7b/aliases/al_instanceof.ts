class Foo { a = 1; }
function go(x: any): any { const out: any[] = []; { const M = Array; out.push(x instanceof M); } { const M: any = Foo; out.push(x instanceof M, new Foo() instanceof M); } return out; }
function run(): any { return go([]); }
export function probe(): string {
  return JSON.stringify(run());
}
