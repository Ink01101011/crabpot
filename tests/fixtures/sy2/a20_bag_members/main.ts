class A { declare late: string; init() { this.late = 'L'; } read() { return String(this.late); } }
class B extends A { go() { const before = this.read(); this.init(); return before + '>' + this.read() + '>' + this.late; } }
export function probe() { return new B().go(); }
