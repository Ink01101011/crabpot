const t = (f) => { try { return String(f()); } catch (e) { return e.constructor.name + ': ' + e.message; } };
const j = (v) => JSON.stringify(v);
export function probe() {
  const it = (vals) => ({ [Symbol.iterator]: function () { let i = 0; return { next: () => i < vals.length ? { value: vals[i++], done: false } : { value: undefined, done: true } }; } });
  return [t(() => j([...new Map(it([[1, 'a'], ['x', 2]])).entries()])), t(() => new Map(it([5])).size), t(() => j([...new Set(it([1, 1, 2, '2'])) ])),
    t(() => j(Object.fromEntries(it([['a', 1], ['a', 2], [1, 3]])))), t(() => Object.fromEntries(it(['ab']))),
    t(() => { const [x, y, z] = it([1]); return j([x, y === undefined, z === undefined]); }), t(() => { const [x, y] = it(['s', 't']); return x + y; })].join('|');
}
