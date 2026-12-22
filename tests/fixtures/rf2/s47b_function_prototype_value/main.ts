const t = (f) => { try { return String(f()); } catch (e) { return e.constructor.name + ': ' + e.message; } };
const j = (v) => JSON.stringify(v);
export function probe() {
  function f(a) { return a; }
  const fp = Function.prototype;
  return [typeof fp, String(fp()), Object.getPrototypeOf(f) === fp, Object.getPrototypeOf(fp) === Object.prototype, Object.getPrototypeOf(() => 1) === fp, String(fp), fp.toString.call(fp)].join('|');
}
