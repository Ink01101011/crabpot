function It(n) { this.n = n; } It.prototype[Symbol.toStringTag] = "Itt";
export function probe() { class C extends It {} return String(new C(3)); }
