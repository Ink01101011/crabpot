class P { constructor(x, y) { this.x = x } }
class D { constructor(a, b = 1, c) { this.a = a } }
class R { constructor(a, ...r) { this.a = a } }
class S extends P {}
export function probe() { return [P.length, D.length, R.length, S.length].join() }
