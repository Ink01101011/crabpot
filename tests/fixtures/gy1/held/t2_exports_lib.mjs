export function* def(n) { yield n; yield n + 1; }
export function* g(n) { yield n * 10; yield n * 10 + 1; }
export { g as h };
export class K { *m(n = 0) { yield n; yield* [n, n]; } }
