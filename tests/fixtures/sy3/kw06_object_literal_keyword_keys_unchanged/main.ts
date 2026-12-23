export function probe(): string {
  const o: any = { from: 1, in: 2, class: 3 };
  o.is = 4;
  const { from, class: k } = o;
  return JSON.stringify([o.from, o['in'], from, k, o]);
}
