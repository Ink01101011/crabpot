class A { xs: number[] = []; add(k: number) { this.xs.push(k); return this.xs; } run() { const f = this.add.bind(this); const r = f(1); this.xs.push(2); f(3); return r === this.xs ? r.join() : 'other'; } }
const a = new A(), b = new A(); console.log(a.run(), b.run(), a.xs === b.xs);
export {};
