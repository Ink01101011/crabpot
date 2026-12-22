const t = (f) => { try { return String(f()); } catch (e) { return e.constructor.name + ': ' + e.message; } };
const j = (v) => JSON.stringify(v);
export function probe() {
  const funcToString = Function.prototype.toString;
  const hasOwnProperty = Object.prototype.hasOwnProperty;
  const isNative = (v) => /\{\s*\[native code\]\s*\}$/.test(funcToString.call(v));
  function mine(a) { return a; }
  const bound = mine.bind(null);
  return [funcToString.call(hasOwnProperty), isNative(hasOwnProperty), isNative(Object.prototype.toString), isNative(mine), isNative(bound), funcToString.call(funcToString), funcToString.call(mine), t(() => funcToString.call('x'))].join('|');
}
