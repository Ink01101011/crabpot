// A default that reads its own parameter or a later one: a ReferenceError when it runs, and only then.
const said = (f) => { try { return String(f()); } catch (e) { return e.name + ': ' + e.message; } };
function later(a = b, b = 2) { return a + b; }
function self(a = a) { return a; }
const arrow = (a = b, b = 2) => a + b;
function held(o = { f: () => b }, b = 2) { return o.f() + b; }
function body(a = b, b = 2) { const c = 5; { const a = c; b += a; } return b; }
class K { m(a = b, b = 2) { return a + b; } static s(a = b, b = 2) { return a + b; } }
class C { constructor(a = b, b = 2) { this.v = a + b; } }
function rec(n, a = n > 1 ? rec(n - 1) : b, b = 2) { return a + b; }
export function probe() {
  const out = [];
  for (const args of [[], [1], [undefined, 3], [1, 3]]) {
    out.push(said(() => later(...args)), said(() => self(...args)), said(() => arrow(...args)));
    out.push(said(() => body(...args)), said(() => new K().m(...args)), said(() => K.s(...args)), said(() => new C(...args).v));
  }
  out.push(said(() => held()), said(() => held(undefined, 7)), said(() => rec(2)), said(() => rec(2, 1)), said(() => rec(1, 1)));
  return JSON.stringify(out);
}
