class A { n = 1; z = 2; m() { return this.n; } get() { return this.m; } }
class B extends A { m() { return this.z; } }
for (const o of [new A(), new B()]) { const f = o.get(); try { f(); } catch (e: any) { console.log(e.message); } }
export {};
