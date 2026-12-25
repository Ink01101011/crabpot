class E1 extends Error { constructor(m: string, o?: any) { super(m, o); } why() { return this.cause; } get w() { return this.cause; } arrow() { return [1].map(() => this.cause)[0]; } later() { return () => this.cause; } has() { return 'cause' in this; } }
class E2 extends Error { why(): any { return this.cause; } depth(): number { const c: any = this.cause; return c instanceof E2 ? 1 + c.depth() : c === undefined ? 0 : 1; } }
class E3 extends E1 { both() { return [this.why(), this.cause, this.name, this.message, typeof this.cause].join(); } }
class E4 extends Error { msg() { return (this.cause as any)?.message ?? 'none'; } pick() { const { cause } = this; return cause; } }
class Declared extends Error { cause = 'field'; why() { return this.cause; } }
class Child extends Declared { again() { return this.cause; } }
class Getter extends Error { get cause() { return 'getter'; } }
class GetterChild extends Getter { again() { return this.cause; } }
class Writes extends Error { set(x: any) { this.cause = x; return this.cause; } bump() { this.cause = (this.cause as any) + 1; return this.cause; } }
class WritesChild extends Writes { again() { return this.cause; } }
const s = (x: any) => (x instanceof Error ? `<${x.message}>` : String(x));
for (const o of [{ cause: 1 }, { cause: undefined }, { cause: null }, {}, undefined, { cause: new Error('in') }]) {
  const a = new E1('a', o), c = new E3('c', o), d: any = new E4('d', o as any), b = new E2('b', o as any);
  console.log(s(a.why()), s(a.w), s(a.arrow()), s(a.later()()), a.has(), s(b.why()), b.depth(), d.msg(), s(d.pick()), s(c.cause), typeof c.both());
  console.log(s(new Declared('m', o as any).why()), s(new Child('m', o as any).again()), s(new GetterChild('m', o as any).again()));
  const w = new WritesChild('w', o as any); console.log(s(w.again()), Object.keys(w).join(), s(w.set(4)), s(w.bump()), s(w.again()), Object.keys(w).join(), w.cause);
}
const chain = new E2('3', { cause: new E2('2', { cause: new E1('1', { cause: 'root' }) }) } as any);
const walked: string[] = []; let e: any = chain; while (e) { walked.push(e.message ?? e); e = e.cause; } console.log(walked.join(), chain.depth());
const p = new E1('p', { cause: 1 }), q = new E1('q', { cause: 2 }), r: any = p; r.cause = 9; console.log(p.why(), q.why());
console.log(new E3('x', { cause: 7 }).both());
function f(cause: string) { const e = new E1('m', { cause }); { const cause = 'inner'; return [e.why(), cause].join(); } } console.log(f('param'));
try { throw new E2('t', { cause: 'thrown' } as any); } catch (err: any) { console.log(err.why()); }
export {};
