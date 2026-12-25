class A { n = 1; m(): any { return 'm' + this.n; } patch() { this.m = () => 'patched' + this.n; } g() { return this.m; } }
const a = new A(), b = new A(); const before = a.g(); a.patch(); console.log(a.g()(), a.m(), b.m(), b.g().call(a), before === b.g());
export {};
