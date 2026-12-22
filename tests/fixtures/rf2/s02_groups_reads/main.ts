const t = (f) => { try { return String(f()); } catch (e) { return e.constructor.name + ': ' + e.message; } };
const j = (v) => JSON.stringify(v);
export function probe() {
  const g = /(?<a>x)/.exec('x').groups;
  return [typeof g.toString, typeof g.constructor, typeof g.valueOf, g.a, t(() => String(g)), t(() => g + ''), j(g), j(Object.keys(g))].join('|');
}
