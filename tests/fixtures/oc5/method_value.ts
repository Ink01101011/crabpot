// J105-OC5 item 2: a method of a class instance taken as a value. `method_value.out` is what Node v26.13.0 prints.
const log: string[] = [];
class Base { n = 1; hi() { return 'hi'; } }
class K extends Base {
  arr: number[] = [];
  _m = 1;
  free(x: number) { return x + 1; }
  callHi() { return this.hi(); }
  field() { return this.arr.length; }
  inc() { this.n++; }
  add(x: number) { this.n += x; return this; }
  set(x: number) { this.n = x; }
  setM(x: number) { this._m = x; }
  getM() { return this._m; }
  dyn(k: string) { return (this as any)[k]; }
  setDyn(k: string) { (this as any)[k] = 1; }
  destr() { const { n, arr } = this; return n + arr.length; }
  spread() { return { ...this }; }
  inst() { return this instanceof K; }
  isIn() { return 'n' in this; }
  opt() { return (this as any)?.n; }
  arrow(x: number) { return [x].map((y) => y + this.n); }
  truthy() { return this ? 1 : 2; }
  self() { return [typeof this, this === undefined, `${this}`]; }
  inner() { try { return this.n; } catch (e: any) { return e.name + ':' + e.message; } finally { log.push('finally'); } }
  innerSet() { try { this.n = 1; } catch (e: any) { return e.message; } return 'set'; }
  order() { this.n = (log.push('right side'), 1); }
  order2() { return this.free(log.push('argument')); }
  late(x: number) { return x > 1 ? x : this.n; }
  pad(a: number, b = 5, c?: number) { return [a, b, c === undefined]; }
  rest(...xs: number[]) { return xs.length; }
}
const names = ['free', 'callHi', 'field', 'inc', 'add', 'set', 'setM', 'getM', 'dyn', 'setDyn', 'destr', 'spread', 'inst', 'isIn',
  'opt', 'arrow', 'truthy', 'self', 'inner', 'innerSet', 'order', 'order2', 'late', 'pad', 'rest'];

function attempt(f: () => unknown): string {
  try { return JSON.stringify(f()) ?? 'undefined'; } catch (e: any) { return (e.constructor === TypeError) + ' ' + e.message; }
}

function everyMethod() {
  for (const name of names) {
    const k: any = new K(), method: any = k[name];
    console.log(name, attempt(() => method(1)), attempt(() => method.call(k, 1)), attempt(() => method.call(null, 2)), log.splice(0));
  }
}

function sites() {
  const k = new K();
  const { free, inc, n } = k;
  const { free: go = null, nope = 4, ...others } = k as any;
  const direct = k.free, any: any = new K();
  console.log(free(1), go(2), nope, n, Object.keys(others), free === direct, any.free === free, any.inc === free, typeof inc);
  console.log([1, 2].map(free), [3, 1, 2].filter((x) => free(x) > 2), attempt(() => [1].forEach(inc)));
  inc.call(k);
  k.free = (x: number) => x * 100;
  const { free: own } = k;
  console.log(k.n, own(2), new K().free(2), inc.name, String(attempt(() => (0, any.inc)())));
  const use = ({ free, n }: K) => free(n), pick = (o: any) => { const { free } = o; return free(1); };
  console.log(use(new K()), pick(new K()), pick({ free: (x: number) => x + 5 }));
}

async function later() {
  class A {
    n = 1;
    async go(x: number) { await null; return this.n + x; }
    *each() { yield 1; yield this.n; }
  }
  const { go, each } = new A();
  const answer = await go(1).catch((e: any) => 'caught ' + e.message);
  const bound = await go.call(new A(), 1);
  console.log(answer, bound, attempt(() => [...(each as any)()]));
}

everyMethod();
sites();
later();
export {};
