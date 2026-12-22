export function probe(): string {
  return [Number.parseInt === parseInt, Number.parseFloat === parseFloat, Number.isNaN === isNaN, typeof Number.isNaN].join(',');
}
