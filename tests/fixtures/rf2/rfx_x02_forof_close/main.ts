const t = (f) => { try { return String(f()); } catch (e) { return e.constructor.name + ': ' + e.message; } };
const j = (v) => JSON.stringify(v);
const mk = (log, n, ret) => ({ [Symbol.iterator]: function () { let i = 0; return { next: () => { log.push('n' + i); return i < n ? { value: ['k' + i, i++], done: false } : { value: undefined, done: true }; }, return: ret === undefined ? () => { log.push('r'); return {}; } : ret }; } });
export function probe() {
  const l1 = []; for (const v of mk(l1, 3)) { if (v[1] === 1) break; } l1.push('after');
  const l2 = []; const r2 = t(() => { for (const v of mk(l2, 3)) { throw new RangeError('body'); } });
  const l3 = []; for (const v of mk(l3, 2)) { } l3.push('end');
  const l4 = []; const first = (it) => { for (const v of it) { return v[0]; } return 'none'; }; const r4 = first(mk(l4, 3)); l4.push('ret');
  return [j(l1), r2, j(l2), j(l3), r4, j(l4)].join('|');
}
