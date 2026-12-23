export function probe(): string {
  const o = { a: 1, get b() { return { c: [1, 2] }; }, get u() { return undefined; } };
  return JSON.stringify(o) + '|' + JSON.stringify([o], null, 1).length;
}
