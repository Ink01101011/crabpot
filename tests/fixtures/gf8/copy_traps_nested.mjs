const er = (f) => { try { return f(); } catch (e) { return e.name + ': ' + e.message; } };
const log = []; const take = () => log.splice(0).join();
const h = { get(o, k, r) { log.push(String(k)); return Reflect.get(o, k, r); }, has(o, k) { log.push('has ' + String(k)); return k in o; } };
const px = (v, g = h) => new Proxy(v, g); const show = (a) => a.map((x) => (x === undefined ? 'U' : x)).join('|') + ':' + a.length;
export function probe() {
  try { return JSON.stringify((() => { const t = [1, 2, 3]; const p = px(px(t)); const r = p.toReversed(); t.push(4); const w = p.with(0, 'z'); w[1] = 'q'; const s = p.toSpliced(1, 2); return [r, w, s, t, take()]; })()); } catch (e) { return e.name + ': ' + e.message; }
}
