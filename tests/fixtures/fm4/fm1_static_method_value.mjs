const isArr = Array.isArray;
const keys = Object.keys;
const max = Math.max;
export function probe() { return [isArr([]), isArr('x'), keys({ a: 1, b: 2 }).join(''), max(1, 3, 2), [[1], 2].map(isArr).join('')].join(','); }
