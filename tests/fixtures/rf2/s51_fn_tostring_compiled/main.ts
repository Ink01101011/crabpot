const t = (f) => { try { return String(f()); } catch (e) { return e.constructor.name + ': ' + e.message; } };
const j = (v) => JSON.stringify(v);
export function probe() {
  const fts = Function.prototype.toString;
  function mine(a) { return a; }
  return [fts.call(mine), t(() => fts.call({})), t(() => fts.call(1))].join('|');
}
