const sym = Symbol.for('constructDateFrom');
function make(date: unknown, value: number): Date {
  if (typeof date === 'object' && date !== null && sym in date) return (date as any)[sym](value);
  if (date instanceof Date) return new (date.constructor as DateConstructor)(value);
  return new Date(value);
}
export function probe(): string {
  const d = new Date(0);
  const fns = [make(d, 86400000).getTime(), make(null, 5).getTime(), sym in d, sym in [], sym in {}, sym in new Map(), sym in (Array as any)];
  return fns.join('|');
}
