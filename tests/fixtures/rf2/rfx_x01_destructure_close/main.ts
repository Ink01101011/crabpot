const t = (f) => { try { return String(f()); } catch (e) { return e.constructor.name + ': ' + e.message; } };
const j = (v) => JSON.stringify(v);
const mk = (log, n, ret) => ({ [Symbol.iterator]: function () { let i = 0; return { next: () => { log.push('n' + i); return i < n ? { value: ['k' + i, i++], done: false } : { value: undefined, done: true }; }, return: ret === undefined ? () => { log.push('r'); return {}; } : ret }; } });
export function probe() {
  const l1 = []; const [a] = mk(l1, 3);
  const l2 = []; const [b, c, d] = mk(l2, 2);
  const l3 = []; const [e2, f2] = mk(l3, 2);
  const l4 = []; const r4 = t(() => { const [x] = mk(l4, 3, () => { throw new RangeError('ret'); }); return x; });
  const l5 = []; const r5 = t(() => { const [x] = mk(l5, 3, () => 5); return x; });
  const l6 = []; const r6 = t(() => { const [x] = mk(l6, 3, 7); return x; });
  return [j(a), j(l1), j([b, c, d]), j(l2), j(l3), r4, j(l4), r5, r6].join('|');
}
