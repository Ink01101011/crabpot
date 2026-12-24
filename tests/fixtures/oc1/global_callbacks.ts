export function viaShadow(xs: any[]) { const String = (x: any) => 'mine' + x; return [xs.map(String), xs.map(globalThis.String)]; }
export function param(globalThis: any, xs: any[]) { return xs.map(globalThis.String); }
export function local(xs: any[]) { const globalThis: any = { String: (x: any) => '<' + x + '>' }; return xs.map(globalThis.String); }
export function probe(): string {
  const xs: any[] = ['1', 0, 'x', null, true]; const n = xs.map(globalThis.Number);
  return JSON.stringify([xs.map(globalThis.String), n, n[0] + 1, xs.filter(globalThis.Boolean), xs.some(globalThis.Boolean), xs.every(globalThis.Boolean), xs.findIndex(globalThis.Boolean), ['10', '10', '10'].map(globalThis.parseInt), ['1.5', '2'].map(globalThis.parseFloat),
    viaShadow([1]), param({ String: (x: any) => x + 1 }, [1]), local([1]), Array.from([1, 2], globalThis.String), [1, 2].map(globalThis.String).join('') === '12', [1, NaN].filter(globalThis.isNaN).length]);
}
