function f(this: any, a: any): any { return [this === undefined || this === null ? 'none' : this.q, a]; }
const g = (a: any) => a;
function go(r: any): any { return [r.apply({ q: 1 }, [2]), r.call({ q: 3 }, 4), r.bind({ q: 5 })(6)]; }
function run(): any { return [go(f), go(g), go({ apply: (...x: any[]) => x.length, call: (...x: any[]) => x.length, bind: (...x: any[]) => (y: any) => y + x.length }), f.apply({ q: 7 }, [8])]; }
export function probe(): string {
  return JSON.stringify(run());
}
