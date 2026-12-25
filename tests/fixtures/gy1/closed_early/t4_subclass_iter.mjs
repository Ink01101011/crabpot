const log = [];
class C { constructor() { this.t = 'C'; } *[Symbol.iterator]() { try { yield this.t; yield 2; } finally { log.push('c'); } } }
class D extends C { constructor() { super(); this.t = 'D'; } }
class E extends C { *[Symbol.iterator]() { yield 'E'; yield* [1]; } }
export function probe() { for (const o of [new C(), new D(), new E()]) { for (const x of o) { log.push(x); break; } const [a, b] = o; log.push(a, b, [...o].length, new Set(o).size); } return JSON.stringify(log); }
