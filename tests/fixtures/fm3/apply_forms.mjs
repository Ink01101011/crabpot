function f(a, b) { return [this === undefined ? 'U' : this.t, a, b].join(':'); }
const t = { t: 'T' };
export function probe() {
  return [f.apply(t, [1, 2]), f.apply(t), f.apply(t, null), f.apply(t, { length: 2, 0: 'x' }), f.apply(undefined, ['p']), f.apply(t, [1, 2, 3])].join('|');
}
