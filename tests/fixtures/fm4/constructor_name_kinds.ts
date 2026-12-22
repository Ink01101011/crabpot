class K {}
export function probe(): string {
  const vs: any[] = [[], {}, new Map(), new Set(), new Date(0), /x/, 1, 's', true, new K(), new TypeError('t')];
  return vs.map((v) => v.constructor.name).join(',');
}
