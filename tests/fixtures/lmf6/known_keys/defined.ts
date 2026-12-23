// The name is given to a builtin that defines a property. A class of the builtin's name is no builtin.
const NAME = 'toString';
const own: any = (...a: any[]) => a.join('|') + 'own';
export function probe(): string {
  const a: any = { a: 1 };
  Reflect.set(a, NAME, own);
  const b: any = { a: 1 };
  Object.defineProperties(b, { hasOwnProperty: { value: own }, propertyIsEnumerable: { value: own } });
  const c: any = Object.fromEntries([['set', own], [`has`, own], ['a', 1]]);
  const d: any = Object.create({}, { delete: { value: own } });
  const e: any = { a: 1 };
  Object.defineProperty(e, NAME, { value: own });
  return JSON.stringify([
    a.toString(16) == '16own',
    b.hasOwnProperty('a') + 1,
    b.propertyIsEnumerable('a'),
    c.set('k'),
    c.has('k', 'l'),
    d.delete('k', 'l'),
    e.toString(2),
  ]);
}
