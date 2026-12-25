const er = (f) => { try { return f(); } catch (e) { return e.name + ': ' + e.message; } };
const log = [];
const h = { get(o, k, r) { log.push(String(k)); return Reflect.get(o, k, r); }, has(o, k) { log.push('has ' + String(k)); return k in o; } };
const px = (v, g = {}) => new Proxy(v, g);
export function probe() {
  return (() => { try { return JSON.stringify((() => { const t = [1, 2]; const p = px(t); const rows = [p, p, t]; const a = rows.flat(); t.push(3); p[0] = 9; const b = rows.flat(); a.push('x'); return [a, b, t, rows.length]; })()); } catch (e) { return e.name + ': ' + e.message; } })();
}
