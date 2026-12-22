function f() {}
export function probe() { return [String(f.bind(null)), String(parseInt)].join('|'); }
