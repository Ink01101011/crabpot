const er = (f) => { try { return f(); } catch (e) { return e.name + ': ' + e.message; } };
const log = []; const take = () => log.splice(0).join();
const h = { get(o, k, r) { log.push(String(k)); return Reflect.get(o, k, r); }, has(o, k) { log.push('has ' + String(k)); return k in o; } };
const px = (v, g = h) => new Proxy(v, g); const show = (a) => a.map((x) => (x === undefined ? 'U' : x)).join('|') + ':' + a.length;
export function probe() {
  try { return JSON.stringify((() => { const a = [1, 2, 3], b = a; const out = []; for (let i = 0; i < 3; i++) { out.push(a.with(i, 0), a.toSpliced(i, 1, 'x', 'y'), a.toReversed()); b[i] += 10; } const go = (x, n) => n ? go(x.toReversed().with(0, n), n - 1) : x; out[0].push(99); return [out, a, go([5, 6, 7], 4), a.toReversed() === a, Object.freeze([2, 1]).toReversed(), Object.freeze([2, 1]).with(0, 5), Object.freeze([2, 1]).toSpliced(0, 1)]; })()); } catch (e) { return e.name + ': ' + e.message; }
}
