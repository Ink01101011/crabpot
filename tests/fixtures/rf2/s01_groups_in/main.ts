const t = (f) => { try { return String(f()); } catch (e) { return e.constructor.name + ': ' + e.message; } };
const j = (v) => JSON.stringify(v);
export function probe() {
  const g = /(?<a>x)(?<b>y)?/.exec('x').groups;
  return ['toString' in g, 'a' in g, 'b' in g, 'constructor' in g, 'hasOwnProperty' in g, '__proto__' in g, 'valueOf' in g].join('|');
}
