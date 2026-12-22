function three(a: any, b: any, c: any): string { return [typeof a, typeof b, typeof c].join('/'); }
export function probe(): string {
  const out: string[] = [];
  out.push(three.call(null, 1));
  out.push(three.apply(null, [1, 2, 3, 4]));
  out.push(three.bind(null)(1, 2));
  out.push([1].map((a: any, b: any, c: any, d: any) => typeof d).join());
  const g: any = three;
  try { out.push(g(1)); } catch (e) { out.push('E:' + (e as Error).message); }
  return out.join('|');
}
