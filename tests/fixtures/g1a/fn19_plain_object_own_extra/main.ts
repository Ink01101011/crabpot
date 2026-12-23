function call(x: any) { return x.slice(1, 2, 3); }
export function probe(): string { return call({ slice: (a: any, b: any, c: any) => a + b + c }); }
