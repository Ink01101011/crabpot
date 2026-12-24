// J105-OC8: an argument writes a member of the called name; JS read the member before the arguments ran.
class Bus { n = 1; send(x: any): any { return this.n + x; } push(x: any): any { return 'bus' + x; } two(a: any, b: any): any { return [this.n, a, b]; } }
class Field { n = 2; send: any = (x: any) => 'field' + this.n + x; }
class Self { n = 3; send: any = function (this: any, x: any) { return this.n + x; }; go(): any { return this.send((this.send = g, 1)); } }
const g: any = function (x: any) { return 'new' + x; };
const t = (f: any): any => { try { return f(); } catch (e: any) { return e.name + ':' + e.message; } };
const twice = (f: any, o: any): any => [f(o), f(o)];
const send = (o: any): any => o.send((o.send = g, 1));
const push = (o: any): any => o.push((o.push = g, 1));
const out: any[] = [];
out.push(twice(send, { k: 5, send(x: any): any { return this.k + x; } }), twice(send, new Bus()), twice(send, new Field()));
out.push([new Self()].map((s) => [s.go(), s.go()]), twice(push, { push: (x: any) => 'own' + x }), twice(push, new Bus()));
for (const f of [
  (o: any) => o.send((() => { if (o.n) { o.send = g; } return 1; })()),
  (o: any) => o.send((function () { for (const v of [g]) o.send = v; return 1; })()),
  (o: any) => o.send((o['send'] = g, 1)),
  (o: any) => o.send(([o.send] = [g], 1)),
  (o: any) => o.send((({ a: o.send } = { a: g }), 1)),
  (o: any) => o?.send((o.send = g, 1)),
  (o: any) => o.send(o.send((o.send = g, 1))),
]) out.push(twice(f, new Bus()));
out.push(twice((o: any) => o.two(...[(o.two = g, 1), 2]), new Bus()));
const gone: any = { send: (x: any) => 'gone' + x };
out.push([((o: any) => o.send(delete o.send))(gone), 'send' in gone]);
out.push(t(() => ((o: any) => o.send((o.send ??= g, 1)))({ k: 1 })), t(() => send(null)));
// A function handed on, not called on the spot, and a member of another object, change nothing.
const other: any = {}, list: any[] = [1], map: any = new Map([['k', 1]]);
out.push([((o: any) => o.two(() => { o.two = g; }, 1).length)(new Bus()), list.push((other.push = 2)), list, ((o: any) => o.push((other.push = 3, 4)))(list)]);
out.push([((s: any) => s.concat((other.concat = 'x', 'y')))('a'), ((m: any) => m.get((other.get = 2, 'k')))(map), /b/.test((other.test = 'abc')), (5.123).toFixed((other.toFixed = 1)), other]);
console.log(JSON.stringify(out));
