function outer(a: number): string {
  function inner(): number { if (typeof a === 'function') return -1; return arguments.length; }
  return inner(1, 2, 3 as never) + ':' + a;
}
export function probe(): string {
  return [outer(7), outer(8)].join(' | ');
}
