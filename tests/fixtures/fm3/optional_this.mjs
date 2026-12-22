const o = { v: 7, m() { return this === o ? this.v : 'other'; }, n: null };
const k = 'm';
export function probe() {
  const nil = null;
  return [o.m?.(), o?.[k]?.(), o?.m(), o.n?.(), nil?.m(), String(o.missing?.())].join(',');
}
