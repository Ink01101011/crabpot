const t = (f) => { try { return String(f()); } catch (e) { return e.constructor.name + ': ' + e.message; } };
const j = (v) => JSON.stringify(v);
const mk = (log, n, ret) => ({ [Symbol.iterator]: function () { let i = 0; return { next: () => { log.push('n' + i); return i < n ? { value: ['k' + i, i++], done: false } : { value: undefined, done: true }; }, return: ret === undefined ? () => { log.push('r'); return {}; } : ret }; } });
export function probe() {
  const l1 = []; const r1 = t(() => new WeakMap(mk(l1, 3)));
  const l2 = []; const m = new Map(mk(l2, 2));
  const l3 = []; const s = new Set(mk(l3, 2));
  const l4 = []; const o = Object.fromEntries(mk(l4, 2));
  const l5 = []; const a = Array.from(mk(l5, 2)); const l6 = []; const sp = [...mk(l6, 2)];
  return [r1, j(l1), m.size, j(l2), s.size, j(l3), j(o), j(l4), a.length, j(l5), sp.length, j(l6)].join('|');
}
