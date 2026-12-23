// The name is a constant key: a const (below its use too, local, of a const), a template, a pattern's target.
const own: any = (...a: any[]) => a.join('|') + 'own';
function late(o: any): any {
  o[LATE] = own;
  return o.toString(16) + (255).toString(16);
}
const HAS = 'hasOwnProperty';
const AGAIN = HAS;
const SET = `set`;
const LATE = 'toString';
export function probe(): string {
  const DEL = 'delete' as const;
  const lit: any = { [AGAIN]: own, [`propertyIsEnumerable`]: own, a: 1 };
  const put: any = { a: 1 };
  put[SET] = own;
  put[DEL] = own;
  put[`has`] = own;
  const pat: any = { a: 1 };
  [pat.call] = [own];
  ({ x: pat['apply'], y: pat[AGAIN] = own } = { x: own } as any);
  const same = put;
  return JSON.stringify([
    late({ a: 1 }),
    lit.hasOwnProperty('a') == 'aown',
    lit.propertyIsEnumerable('a') + 1,
    same.set('k'),
    same.delete('k', 'l'),
    same.has('k', 'l'),
    pat.call(null, 1),
    pat.apply(null, [1]),
    pat.hasOwnProperty('a') ? 1 : 0,
    pat.hasOwnProperty('b'),
  ]);
}
