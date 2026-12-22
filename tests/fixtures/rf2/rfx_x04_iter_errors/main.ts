const t = (f) => { try { return String(f()); } catch (e) { return e.constructor.name + ': ' + e.message; } };
const j = (v) => JSON.stringify(v);
export function probe() {
  const throwsNext = { [Symbol.iterator]: function () { return { next() { throw new RangeError('next'); } }; } };
  const badResult = { [Symbol.iterator]: function () { return { next() { return 3; } }; } };
  const noNext = { [Symbol.iterator]: function () { return {}; } };
  const nonCallable = { [Symbol.iterator]: 7 };
  return [t(() => { const [a] = throwsNext; return a; }), t(() => new Set(throwsNext).size), t(() => { const [a] = badResult; return a; }),
    t(() => new Map(badResult).size), t(() => Object.fromEntries(badResult)), t(() => { const [a] = noNext; return a; }),
    t(() => new Set(nonCallable).size), t(() => new Map(nonCallable).size), t(() => Object.fromEntries(nonCallable)),
    t(() => { const [a] = nonCallable; return a; })].join('|');
}
