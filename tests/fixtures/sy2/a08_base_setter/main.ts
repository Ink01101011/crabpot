class A { log: string[] = []; set v(x: number) { this.log.push('set' + x); } get v() { return 42; } }
class B extends A { go() { this.v = 3; return this.v; } }
export function probe() { const b = new B(); const r = b.go(); return [r, b.log.join(), Object.keys(b).join()].join('|'); }
