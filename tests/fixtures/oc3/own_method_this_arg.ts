export function m(o: any) { return o.map((x: any) => x, 5); } export function f3(o: any) { return o.map(function (x: any) { return x; }, 6); }
export function probe(): string { const o = { map: (...a: any[]) => a.slice(1) }; return JSON.stringify([m(o), f3(o), m([1])]); }
