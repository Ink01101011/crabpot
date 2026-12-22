const t = (f) => { try { return String(f()); } catch (e) { return e.constructor.name + ': ' + e.message; } };
const j = (v) => JSON.stringify(v);
export function probe() {
  const it = { [Symbol.iterator]: function () { let i = 0; return { next: () => (i < 3 ? { value: i++, done: false } : { value: undefined, done: true }) }; } };
  const out = [];
  for (const v of it) out.push(v);
  const [a, b] = it;
  return [j(out), j([...it]), j(Array.from(it)), a, b, j(new Set(it).size), j(Object.keys(it))].join('|');
}
