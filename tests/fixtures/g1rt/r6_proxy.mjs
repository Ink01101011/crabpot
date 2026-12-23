function F() {} function d() {} function ff() {} function own(o, k) { const d = Object.getOwnPropertyDescriptor(o, k); return d === undefined ? 'none' : [d.value === undefined ? 'U' : d.value, d.writable === undefined ? 'U' : d.writable, d.enumerable, d.configurable, typeof d.get, typeof d.set] }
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
  const log = []; const d = new Proxy({ value: 1, enumerable: true }, { has(t, k) { log.push('has ' + String(k)); return k in t }, get(t, k) { log.push('get ' + String(k)); return t[k] } }); const o = Object.defineProperty({}, 'y', d); return [own(o, 'y'), log];
}
function e1() {
  const d = new Proxy(Object.create({ value: 1, enumerable: true }), {}); return own(Object.defineProperty({}, 'y', d), 'y');
}
export function probe() {
  return JSON.stringify([
    at(e0),
    at(e1),
  ]);
}
