export function probe(): string {
  const out: string[] = [];
  out.push([1, 2].map((a: any, b: any, c: any, d: any) => typeof d + ':' + typeof c).join());
  out.push(String([3, 1, 2].sort((a: any, b: any, c: any) => (typeof c === 'undefined' ? a - b : 0))));
  out.push([5].filter((a: any, b: any, c: any, d: any, e: any) => e === undefined).join());
  out.push(String([1, 2, 3].reduce((s: any, x: any, i: any, xs: any, extra: any) => s + x + (extra === undefined ? 1 : 0), 0)));
  return out.join('|');
}
