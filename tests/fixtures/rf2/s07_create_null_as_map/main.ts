const t = (f) => { try { return String(f()); } catch (e) { return e.constructor.name + ': ' + e.message; } };
const j = (v) => JSON.stringify(v);
export function probe() {
  const counts = Object.create(null);
  for (const w of ['constructor', 'toString', 'a', 'a', '__proto__']) counts[w] = (counts[w] || 0) + 1;
  return [j(Object.keys(counts)), counts.constructor, counts.toString, counts.a, counts['__proto__']].join('|');
}
