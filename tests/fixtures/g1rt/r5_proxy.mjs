function bad(e) { return `${e.name}: ${e.message}`; }
function at(run) {
  try {
    const x = run();
    return x === undefined ? 'UNDEF' : x;
  } catch (e) {
    return bad(e);
  }
}
function e0() {
  const log = []; const o = new Proxy({ a: 1, b: 2 }, { get(t, k) { log.push('get ' + String(k)); return t[k] }, ownKeys(t) { log.push('keys'); return Reflect.ownKeys(t) }, getOwnPropertyDescriptor(t, k) { log.push('desc ' + String(k)); return Reflect.getOwnPropertyDescriptor(t, k) } }); const { a, ...r } = o; return [a, r, log];
}
function e1() {
  const o = new Proxy({ a: 1, b: 2 }, {}); const { a, ...r } = o; return [a, r];
}
export function probe() {
  return JSON.stringify([
    at(e0),
    at(e1),
  ]);
}
