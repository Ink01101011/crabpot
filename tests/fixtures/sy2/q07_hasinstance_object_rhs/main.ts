const Even = { [Symbol.hasInstance](n) { return n % 2 === 0; } };
export function probe() { return [2 instanceof Even, 3 instanceof Even].join('|'); }
