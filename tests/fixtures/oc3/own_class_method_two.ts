class R { find(...a: any[]) { return ['own', ...a]; } map(a: any, b: any) { return [typeof a, b]; } }
export function g(o: any, a: any, b: any) { return o.find(a, b); } export function m(o: any) { return o.map((x: any) => x, 5); } export function f3(o: any) { return o.map(function (x: any) { return x; }, 6); }
export function probe(): string { const r = new R(); return JSON.stringify([r.find('a', 2), g(r, 'a', { k: 1 }), m(r), f3(r), m([1]), (r as any).find('a', 2, 3)]); }
