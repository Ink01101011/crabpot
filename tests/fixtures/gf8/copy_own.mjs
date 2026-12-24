const er = (f) => { try { return f(); } catch (e) { return e.name + ': ' + e.message; } };
const log = []; const take = () => log.splice(0).join();
const h = { get(o, k, r) { log.push(String(k)); return Reflect.get(o, k, r); }, has(o, k) { log.push('has ' + String(k)); return k in o; } };
const px = (v, g = h) => new Proxy(v, g); const show = (a) => a.map((x) => (x === undefined ? 'U' : x)).join('|') + ':' + a.length;
export function probe() {
  try { return JSON.stringify((() => { const o = { with: (...a) => a.length, toReversed: () => 'own', toSpliced: () => 'spl' }; return [o.with(1, 2), o.toReversed(), o.toSpliced(), new Uint8Array([1, 2]).length]; })()); } catch (e) { return e.name + ': ' + e.message; }
}
