export function probe(): string {
  let n = 0;
  [, 1].forEach(() => { n++; });
  return String(n);
}
