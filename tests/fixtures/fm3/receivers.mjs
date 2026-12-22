function who() { return this === undefined ? 'U' : Array.isArray(this) ? 'arr' : typeof this; }
const m = new Map([['f', who]]);
export function probe() {
  const arr = [who];
  const o = { who };
  return [arr[0](), o.who(), o['who'](), m.get('f')(), (0, o.who)(), who()].join(',');
}
