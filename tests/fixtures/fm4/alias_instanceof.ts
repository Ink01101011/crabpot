const S = Set;
export function probe(): string {
  const D = Date;
  const xs: unknown[] = [new Set(), new Date(0), {}];
  return xs.map((x) => [x instanceof S, x instanceof D].join('/')).join(',');
}
