const fact = function f(n: number): number { if (typeof n !== 'number') return -1; return n <= 1 ? 1 : n * f(n - 1) + arguments.length - 1; };
export function probe(): string {
  return [fact(5), fact(1), fact.name, fact.length].join(' | ');
}
