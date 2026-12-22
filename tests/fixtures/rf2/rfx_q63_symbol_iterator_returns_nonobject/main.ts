const t = (f) => { try { return String(f()); } catch (e) { return e.constructor.name + ': ' + e.message; } };
const j = (v) => JSON.stringify(v);
export function probe() {
  const bad = { [Symbol.iterator]: () => 5 };
  const bad2 = { [Symbol.iterator]: 7 };
  return [t(() => { for (const v of bad) {} return 'ok'; }), t(() => [...bad2].length), t(() => { const [x] = bad; return x; })].join('|');
}
