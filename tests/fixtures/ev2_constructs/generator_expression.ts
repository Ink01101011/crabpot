// J105-EV2: probes of `generator_expression`; the answers beside it are Node v26.13.0's.
const T = (f: () => any): any => { try { const v = f(); return v === undefined ? 'undefined' : v; } catch (e: any) { return 'E:' + e.name + ':' + e.message; } };
// gen-arg
function p0(): string {
  const r: any[] = [];
  const f = (h: any) => [...h(2)]; r.push(f(function* (a: number) { yield a; yield a * a; }));
  return JSON.stringify(r);
}
// gen-arguments
function p1(): string {
  const r: any[] = [];
  const g: any = function* () { yield arguments.length; yield arguments[1]; }; r.push([...g(4, 5, 6)]);
  return JSON.stringify(r);
}
// gen-break-held
function p2(): string {
  const r: any[] = [];
  const g: any = function* (n: number) { yield n; yield n + 1; };
  const it = g(1); let s = 0; for (const x of it) { s += x; break; } for (const x of it) s += 100; r.push(s, it.next().done);
  return JSON.stringify(r);
}
// gen-closure
function p3(): string {
  const r: any[] = [];
  let n = 0; const g: any = function* () { n += 1; yield n; n += 1; yield n; }; r.push([...g()], n, [...g()]);
  return JSON.stringify(r);
}
// gen-default-order
function p4(): string {
  const r: any[] = [];
  const l: string[] = []; let n = 0; const g: any = function* (a = n++, b = a + n) { l.push('body'); yield a; yield b; n += 10; }; const it = g(); l.push('called ' + n); n = 50; r.push([...it], n, l);
  return JSON.stringify(r);
}
// gen-defaults
function p5(): string {
  const r: any[] = [];
  const g: any = function* (a = 3, b = a + 1) { yield a; yield b; }; r.push([...g()], [...g(9)]);
  return JSON.stringify(r);
}
// gen-define
function p6(): string {
  const r: any[] = [];
  const o: any = { a: 1 }; Object.defineProperty(o, Symbol.iterator, { value: function* (this: any) { yield this.a; yield o; }, enumerable: false }); const xs: any[] = [...o]; r.push(xs.length, xs[0], xs[1] === o, Object.keys(o));
  return JSON.stringify(r);
}
// gen-destruct
function p7(): string {
  const r: any[] = [];
  const g: any = function* (n: number) { yield n; yield n + 1; };
  const it = g(1); const [a] = it; r.push(a, [...it]);
  return JSON.stringify(r);
}
// gen-destruct-empty
function p8(): string {
  const r: any[] = [];
  const g: any = function* (n: number) { yield n; yield n + 1; };
  const it = g(1); const [] = it; r.push([...it].length);
  return JSON.stringify(r);
}
// gen-destruct-over
function p9(): string {
  const r: any[] = [];
  const g: any = function* (n: number) { yield n; yield n + 1; };
  const [a, b, c] = g(1); r.push(a, b, c === undefined);
  return JSON.stringify(r);
}
// gen-destruct-rest
function p10(): string {
  const r: any[] = [];
  const g: any = function* (n: number) { yield n; yield n + 1; };
  const [a, ...b] = g(1); r.push(a, b);
  return JSON.stringify(r);
}
// gen-eq
function p11(): string {
  const r: any[] = [];
  const g: any = function* (n: number) { yield n; yield n + 1; };
  const it = g(1); const m = new Map([[it, 'x']]); r.push(m.get(it), it == it, !it);
  return JSON.stringify(r);
}
// gen-face
function p12(): string {
  const r: any[] = [];
  const g: any = function* (n: number) { yield n; yield n + 1; };
  r.push(g.name, g.length, g.constructor.name, g.constructor === Function, g instanceof Function, Object.getPrototypeOf(g) === Function.prototype);
  return JSON.stringify(r);
}
// gen-forof
function p13(): string {
  const r: any[] = [];
  const g: any = function* (n: number) { yield n; yield n + 1; };
  let s = 0; for (const x of g(3)) s += x; r.push(s);
  return JSON.stringify(r);
}
// gen-from
function p14(): string {
  const r: any[] = [];
  const g: any = function* (n: number) { yield n; yield n + 1; };
  r.push(Array.from(g(4)), Array.from(g(4), (x: number) => x * 2), new Set(g(4)).size, new Map([[1, 2]]).size);
  return JSON.stringify(r);
}
// gen-getter-arg
function p15(): string {
  const r: any[] = [];
  const l: string[] = []; const o = { get a() { l.push('get'); return 1; } }; const g: any = function* ({ a }: any) { l.push('body'); yield a; }; const it = g(o); l.push('called'); r.push([...it], l);
  return JSON.stringify(r);
}
// gen-iife
function p16(): string {
  const r: any[] = [];
  r.push([...(function* () { yield 1; yield 2; })()]);
  return JSON.stringify(r);
}
// gen-iife-for
function p17(): string {
  const r: any[] = [];
  let s = 0; for (const x of (function* () { yield 1; yield 2; })()) s += x; r.push(s);
  return JSON.stringify(r);
}
// gen-infinite
function p18(): string {
  const r: any[] = [];
  const g: any = function* () { let i = 0; while (true) { yield i; i += 1; } }; const o: number[] = []; for (const x of g()) { if ((x as number) > 3) break; o.push(x as number); } r.push(o); const [a, b, c] = g(); r.push(a + b + c);
  return JSON.stringify(r);
}
// gen-iterable
function p19(): string {
  const r: any[] = [];
  const o: any = { [Symbol.iterator]: function* () { yield 1; yield 2; } }; r.push([...o], [...o].length); let s = 0; for (const x of o) { s += x as number; break; } r.push(s);
  return JSON.stringify(r);
}
// gen-lazy
function p20(): string {
  const r: any[] = [];
  const l: string[] = []; const g: any = function* () { l.push('start'); yield 1; l.push('end'); }; const it = g(); l.push('made'); it.next(); l.push('one'); it.next(); r.push(l);
  return JSON.stringify(r);
}
// gen-loop-capture
function p21(): string {
  const r: any[] = [];
  const out: any[] = []; for (const k of ['x', 'y']) { let c = 0; const v = k + '!'; const g: any = function* (p = v) { yield p; yield k; }; out.push([...g()], [...g(1)], c); } r.push(out);
  return JSON.stringify(r);
}
// gen-loop-made
function p22(): string {
  const r: any[] = [];
  const gs: any[] = []; for (let i = 0; i < 3; i++) { gs.push(function* () { yield i; yield i * 10; }); } r.push(gs.map((q) => [...q()]));
  return JSON.stringify(r);
}
// gen-named
function p23(): string {
  const r: any[] = [];
  const g: any = function* walk(n: number): any { yield n; if (n > 0) for (const x of walk(n - 1)) yield x; }; r.push([...g(3)], g.name);
  return JSON.stringify(r);
}
// gen-nested
function p24(): string {
  const r: any[] = [];
  const g: any = function* (n: number) { const h: any = function* (m: number) { yield n + m; n += 1; yield n + m; }; for (const x of h(10)) yield x; const f = () => n; yield f(); }; r.push([...g(1)]);
  return JSON.stringify(r);
}
// gen-new
function p25(): string {
  const r: any[] = [];
  const g: any = function* (n: number) { yield n; yield n + 1; };
  r.push(T(() => new g(1)));
  return JSON.stringify(r);
}
// gen-next
function p26(): string {
  const r: any[] = [];
  const g: any = function* (n: number) { yield n; yield n + 1; };
  const it = g(1); const a = it.next(); r.push(a.value + 1, a.done, it.next(), it.next().done, it.next().value === undefined);
  return JSON.stringify(r);
}
// gen-next-then-for
function p27(): string {
  const r: any[] = [];
  const g: any = function* (n: number) { yield n; yield n + 1; };
  const it = g(1); it.next(); let s = 0; for (const x of it) s += x; r.push(s, [...it]);
  return JSON.stringify(r);
}
// gen-noyield
function p28(): string {
  const r: any[] = [];
  const g: any = function* () {}; r.push([...g()], g().next());
  return JSON.stringify(r);
}
// gen-pattern
function p29(): string {
  const r: any[] = [];
  const g: any = function* ({ a, b = 2 }: any, [c, d]: any = [7, 8], ...rest: any[]) { a += 1; yield a; yield b; yield c + d; yield rest; rest = [0]; yield rest; }; r.push([...g({ a: 1 })], [...g({ a: 1, b: 5 }, [1, 2], 3, 4)], T(() => typeof g(null)));
  return JSON.stringify(r);
}
// gen-promise
function p30(): string {
  const r: any[] = [];
  const g: any = function* (n: number) { yield n; yield n + 1; };
  const e = Object.fromEntries((function* () { yield ['a', 1]; yield ['b', 2]; } as any)()); r.push(e);
  return JSON.stringify(r);
}
// gen-prop
function p31(): string {
  const r: any[] = [];
  const o: any = { g: function* () { yield 1; } }; r.push([...o.g()], o.g().next().value);
  return JSON.stringify(r);
}
// gen-rec-tree
function p32(): string {
  const r: any[] = [];
  const w: any = function* (t: any): any { yield t.v; for (const c of t.c) for (const x of w(c)) yield x; }; r.push([...w({ v: 1, c: [{ v: 2, c: [] }, { v: 3, c: [{ v: 4, c: [] }] }] })]);
  return JSON.stringify(r);
}
// gen-ret-bare
function p33(): string {
  const r: any[] = [];
  const g: any = function* (n: number) { yield 1; if (n) return; yield 2; }; r.push([...g(1)], [...g(0)]);
  return JSON.stringify(r);
}
// gen-return-in-loop
function p34(): string {
  const r: any[] = [];
  const g: any = function* (n: number) { yield n; yield n + 1; };
  const it = g(1); const f = () => { for (const x of it) return x; }; r.push(f(), [...it]);
  return JSON.stringify(r);
}
// gen-running
function p35(): string {
  const r: any[] = [];
  let it: any; const g: any = function* () { yield T(() => it.next()); }; it = g(); r.push(it.next().value);
  return JSON.stringify(r);
}
// gen-same-name
function p36(): string {
  const r: any[] = [];
  let x = 1; const g: any = function* () { x += 1; { const x = 5; yield x; } yield x; }; r.push([...g()], x);
  return JSON.stringify(r);
}
// gen-self
function p37(): string {
  const r: any[] = [];
  const g: any = function* (n: number) { yield n; yield n + 1; };
  const it = g(1); r.push(it[Symbol.iterator]() === it, typeof it[Symbol.iterator]);
  return JSON.stringify(r);
}
// gen-spread
function p38(): string {
  const r: any[] = [];
  const g: any = function* (n: number) { yield n; yield n + 1; };
  r.push([...g(1)], Math.max(...g(5)));
  return JSON.stringify(r);
}
// gen-this
function p39(): string {
  const r: any[] = [];
  const o: any = { a: 5, g: function* () { yield this.a; yield this.a + 1; } }; r.push([...o.g()]);
  return JSON.stringify(r);
}
// gen-this-call
function p40(): string {
  const r: any[] = [];
  const g: any = function* (this: any, k: number) { yield this.b + k; }; r.push([...g.call({ b: 2 }, 3)], [...g.apply({ b: 4 }, [1])], [...g.bind({ b: 7 })(1)]);
  return JSON.stringify(r);
}
// gen-throw-in-loop
function p41(): string {
  const r: any[] = [];
  const g: any = function* (n: number) { yield n; yield n + 1; };
  const it = g(1); r.push(T(() => { for (const x of it) throw new RangeError('b'); }), [...it]);
  return JSON.stringify(r);
}
// gen-throws
function p42(): string {
  const r: any[] = [];
  const g: any = function* () { yield 1; throw new TypeError('in'); }; const it = g(); r.push(it.next().value, T(() => it.next()), it.next().done);
  return JSON.stringify(r);
}
// gen-throws-for
function p43(): string {
  const r: any[] = [];
  const g: any = function* () { yield 1; throw new TypeError('in'); }; r.push(T(() => [...g()]));
  return JSON.stringify(r);
}
// gen-twice
function p44(): string {
  const r: any[] = [];
  const g: any = function* (n: number) { yield n; yield n + 1; };
  const a = g(1), b = g(5); a.next(); r.push(b.next().value, a.next().value, b.next().value);
  return JSON.stringify(r);
}
// gen-typeof
function p45(): string {
  const r: any[] = [];
  const g: any = function* (n: number) { yield n; yield n + 1; };
  r.push(typeof g, typeof g(1), g(1) === g(1));
  return JSON.stringify(r);
}
// gen-undefined-item
function p46(): string {
  const r: any[] = [];
  const g: any = function* () { yield undefined; yield null; }; const xs = [...g()]; r.push(xs.length, xs[0] === undefined, xs[1] === null);
  return JSON.stringify(r);
}
// gen-writes-args
function p47(): string {
  const r: any[] = [];
  const g: any = function* (a: any, b: any) { a = 9; b = b || 1; yield a; yield b; yield arguments.length; }; r.push([...g(1)], [...g(1, 2)]);
  return JSON.stringify(r);
}
export function probe(): string {
  return [
    'gen-arg ' + p0(),
    'gen-arguments ' + p1(),
    'gen-break-held ' + p2(),
    'gen-closure ' + p3(),
    'gen-default-order ' + p4(),
    'gen-defaults ' + p5(),
    'gen-define ' + p6(),
    'gen-destruct ' + p7(),
    'gen-destruct-empty ' + p8(),
    'gen-destruct-over ' + p9(),
    'gen-destruct-rest ' + p10(),
    'gen-eq ' + p11(),
    'gen-face ' + p12(),
    'gen-forof ' + p13(),
    'gen-from ' + p14(),
    'gen-getter-arg ' + p15(),
    'gen-iife ' + p16(),
    'gen-iife-for ' + p17(),
    'gen-infinite ' + p18(),
    'gen-iterable ' + p19(),
    'gen-lazy ' + p20(),
    'gen-loop-capture ' + p21(),
    'gen-loop-made ' + p22(),
    'gen-named ' + p23(),
    'gen-nested ' + p24(),
    'gen-new ' + p25(),
    'gen-next ' + p26(),
    'gen-next-then-for ' + p27(),
    'gen-noyield ' + p28(),
    'gen-pattern ' + p29(),
    'gen-promise ' + p30(),
    'gen-prop ' + p31(),
    'gen-rec-tree ' + p32(),
    'gen-ret-bare ' + p33(),
    'gen-return-in-loop ' + p34(),
    'gen-running ' + p35(),
    'gen-same-name ' + p36(),
    'gen-self ' + p37(),
    'gen-spread ' + p38(),
    'gen-this ' + p39(),
    'gen-this-call ' + p40(),
    'gen-throw-in-loop ' + p41(),
    'gen-throws ' + p42(),
    'gen-throws-for ' + p43(),
    'gen-twice ' + p44(),
    'gen-typeof ' + p45(),
    'gen-undefined-item ' + p46(),
    'gen-writes-args ' + p47(),
  ].join('\n');
}
