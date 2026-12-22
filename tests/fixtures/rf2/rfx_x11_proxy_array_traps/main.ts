const t = (f) => { try { return String(f()); } catch (e) { return e.constructor.name + ': ' + e.message; } };
const j = (v) => JSON.stringify(v);
export function probe() {
  const log = [];
  const arr = [1, 2];
  const h = {
    set(t, k, v, r) { log.push('set ' + String(k) + '=' + String(v)); return Reflect.set(t, k, v, r); },
    deleteProperty(t, k) { log.push('delete ' + String(k)); return true; },
    has(t, k) { log.push('has ' + String(k)); return Reflect.has(t, k); },
  };
  const p = new Proxy(arr, h);
  const out = [t(() => p.push(3, 4)), t(() => p.pop()), t(() => j([...p])), t(() => { let s = 0; for (const v of p) s += v; return s; }),
    t(() => { const [a, b] = p; return a + b; }), t(() => j(Array.from(p))), t(() => j(Array.from(p, (v, i) => v * 10 + i))), t(() => p.length),
    t(() => j(arr)), t(() => Array.isArray(p)), t(() => j(new Set(p).size)), t(() => Math.max(...p))];
  return out.join('|') + '#' + j(log);
}
