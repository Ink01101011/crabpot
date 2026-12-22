function scale(x) { return x * this.f; }
export function probe() { return JSON.stringify([[1, 2].map(scale.bind({ f: 3 })), [1, 2].map(scale, { f: 5 })]); }
