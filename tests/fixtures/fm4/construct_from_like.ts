function constructFrom(date: unknown, value: number | string | Date): Date {
  if (date instanceof Date) return new (date.constructor as DateConstructor)(value);
  return new Date(value);
}
function isDate(v: unknown): boolean {
  return v instanceof Date || (typeof v === 'object' && Object.prototype.toString.call(v) === '[object Date]');
}
export function probe(): string {
  const d = new Date(0);
  return [constructFrom(d, 5).getTime(), constructFrom(1, 6).getTime(), constructFrom(d, '1970-01-01T00:00:00.010Z').getTime(),
    constructFrom(d, d).getTime(), isDate(d), isDate(1), isDate('x'), isDate({}), isDate([]), isDate(new Map())].join(',');
}
