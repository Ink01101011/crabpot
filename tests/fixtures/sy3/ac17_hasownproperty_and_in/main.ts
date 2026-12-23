export function probe(): string {
  const o: any = { get x() { return 1; } };
  return JSON.stringify([o.hasOwnProperty('x'), Object.hasOwn(o, 'x'), 'x' in o, Object.prototype.propertyIsEnumerable.call(o, 'x')]);
}
