function T(f) { try { return JSON.stringify(f()); } catch (e) { return e.name + ': ' + e.message; } }

function pass(x) { return x; }
export function probe() {
  const O = pass(Object);
  const o = { a: 1 };
  return [T(() => O.getOwnPropertyNames(o)), T(() => O.getOwnPropertyDescriptor(o, 'a')), T(() => { O.setPrototypeOf(o, null); return Object.getPrototypeOf(o); }),
    T(() => O.defineProperties({}, { q: { value: 1 } }).q), T(() => O.seal({ s: 1 })), T(() => O.isSealed(O.seal({}))), T(() => O.entries({ e: 1 }))].join(' | ');
}
