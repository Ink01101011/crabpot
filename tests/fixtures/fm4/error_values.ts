export function probe(): string {
  const E = TypeError;
  const e = new E('m');
  const f = new (e.constructor as TypeErrorConstructor)('x');
  return [e instanceof TypeError, E.name, e.constructor === TypeError, f.message, f instanceof E, String(RangeError('r')), E === TypeError].join(',');
}
