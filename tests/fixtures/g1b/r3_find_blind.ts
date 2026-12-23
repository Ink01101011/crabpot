export function probe(): string {
  const a: (number | undefined)[] = [1, , 3];
  let n = 0;
  for (let i = 0; i < a.length; i++) { if (a[i] === undefined) n++; }
  return [a.find((x) => x === undefined) === undefined, a.findIndex((x) => x === undefined), n, a.concat([4]).length].join(' | ');
}
