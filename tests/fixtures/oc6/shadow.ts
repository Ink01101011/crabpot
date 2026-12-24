const onX = () => 'module';
class A { n = 1; onX() { return 'method' + this.n; } run(onX: () => string) { const o = { onX: this.onX }; { const onX = this.onX.bind(this); return [onX(), o.onX === this.onX].join(); } } }
function f(onX: () => string) { return onX(); }
const a = new A(); console.log(a.run(() => 'param'), onX(), f(a.onX.bind(a)), f(onX));
export {};
