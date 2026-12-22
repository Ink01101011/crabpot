export function probe(): string {
  const c: Array<() => number> = [];
  for (let j = 0; j < 3; j++) { c.push(function () { return j; }); }
  let k = 0;
  const d: Array<() => number> = [];
  while (k < 2) { const m = k * 10; d.push(function () { return m + k; }); k++; }
  return c.map((f) => f()).join(',') + '|' + d.map((f) => f()).join(',');
}
