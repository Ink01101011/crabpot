function go(r: any): any { return r.toString(16); }
function run(): any { const o: any = { a: 1 }; Object.defineProperty(o, 'toString', { value: (k: any) => 'd' + k, writable: true, enumerable: true, configurable: true }); return go(o); }
export function probe(): string {
  return JSON.stringify(run());
}
