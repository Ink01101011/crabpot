const o: any = { n: 4 };
o.m = function m(k: number) { return typeof k === 'function' ? -1 : this.n * k + arguments.length; };
export function probe(): string {
  return [o.m(2), o.m(3, 9)].join(' | ');
}
