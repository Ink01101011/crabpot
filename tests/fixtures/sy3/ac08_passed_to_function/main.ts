function read(p: { x: number }): number { return p.x * 2; }
function has(p: object): boolean { return 'x' in p; }
export function probe(): string {
  let n = 3;
  const o = { get x() { return n; } };
  n = 4;
  const { x } = o;
  return JSON.stringify([read(o), has(o), x, `${o.x}`, String(o.x)]);
}
