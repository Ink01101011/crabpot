function go(x: any): any { const O = Object; const f = () => { const O: any = { keys: () => 'inner' }; return O.keys(x); }; const g = (O: any) => O.keys(x); return [O.keys(x), f(), g({ keys: () => 'arg' }), [{ keys: () => 'cb' }].map((O) => O.keys())]; }
function run(): any { return go({ a: 1 }); }
export function probe(): string {
  return JSON.stringify(run());
}
