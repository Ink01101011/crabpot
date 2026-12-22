// for-in over "x".match(/x/) and matchAll items.
export function probe(): string {
  const r: string[] = [];
  const m = "axb".match(/x/);
  if (m) for (const k in m) r.push(k);
  for (const it of "a1b2".matchAll(/\d/g)) {
    for (const k in it) r.push(k);
    r.push(";");
  }
  return r.join(",");
}
