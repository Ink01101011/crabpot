// J105-OC7: an object that holds a function under a name a class of the module has as a method. `duck.out` is what
// Node v26.13.0 prints.
class Bus {
  n = 1;
  send(x: number) { return x + 1; }
}
class Fixed { static k = 5; static send(x: number) { return this.k + x; } }
class Mine { send = (x: number) => x + 200; }
class Late { k = 3; send: any; constructor() { this.send = function (this: any, x: number) { return this.k + x; }; } }
class Loud extends Error { send: any; constructor(m: string) { super(m); this.send = (x: number) => this.message + x; } }
const h = (x: number) => x + 10;
const use = (o: any) => o.send(1);
const show = (name: string, ...values: unknown[]) => console.log(name + ' ' + JSON.stringify(values));

function receivers() {
  show('plain', use({ send: h }), use(new Bus()), use({ k: 5, send(this: any, x: number) { return this.k + x; } }));
  const child: any = Object.create({ send(this: any, x: number) { return this.k + x; } });
  child.k = 4;
  const bare: any = Object.create(null);
  bare.send = h;
  const list: any = [1, 2];
  list.send = function (this: any, x: number) { return this.length + x; };
  const fn: any = () => 1;
  fn.send = h;
  show('others', use(child), use(bare), use(list), use(fn), use(new Mine()), use(new Late()), use(new Loud('m')), use(Fixed));
  show('proxy', use(new Proxy({ send: h }, {})), use(new Proxy(new Proxy({ send: h }, {}), {})));
  show('bound', use({ k: 9, send: function (this: any, x: number) { return this.k + x; }.bind({ k: 3 }) }), use({ send: Math.abs }));
}

function calls() {
  const f = (o: any) => [o.send(), o.send(1), o.send(1, 2, 3)];
  show('arguments', f({ send: (a: any, b: any) => [a === undefined, b === undefined] }), f({ send: (...r: any[]) => r.length }));
  const got: any = { k: 2, get send() { return () => this.k; } };
  show('getter', ((o: any) => o.send())(got));
  const all: any[] = [];
  for (let i = 0; i < 3; i++) all.push({ i, send(x: number) { this.i += x; return this.i * 10 + i; } });
  show('many', all.map(use), all.map(use), all);
  const o: any = { n: [1], send(x: number) { this.n.push(x); return this.n; } };
  const p = o;
  use(p).push(9);
  show('second', o, use(o) === p.n);
  o.send = h;
  show('replaced', use(p));
  try { use({ send() { throw new RangeError('r'); } }); } catch (e: any) { show('throws', e.name, e.message); }
}

function values() {
  const b: any = new Bus();
  const p: any = { zz: b.send, send: b.send };
  show('value', p.zz(1), p.send(2), use(p), b.send.call(5, 1), b.send.apply([], [2]));
}

receivers();
calls();
values();
export {};
