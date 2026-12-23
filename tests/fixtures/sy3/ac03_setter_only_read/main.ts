export function probe(): string {
  let seen = 0;
  const o: any = { set x(v: number) { seen = v; } };
  o.x = 4;
  return JSON.stringify([o.x === undefined, seen, Object.keys(o), JSON.stringify(o), 'x' in o]);
}
