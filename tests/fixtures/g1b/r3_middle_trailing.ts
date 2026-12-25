export function probe(): string {
  const a = [1, , 3];
  const b = [1, ,];
  const c = [, , ,];
  return [a.length, b.length, c.length, JSON.stringify(a), JSON.stringify(b), String(a), b.join('-'), Object.keys(c).length].join(' | ');
}
