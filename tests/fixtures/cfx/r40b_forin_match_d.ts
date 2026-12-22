// J105-CFX: own keys of a match array under the d flag, of its indices array, and of matchAll items with named groups.
export function probe(): string {
  const out: string[] = [];
  const m = /a(?<x>b)?/d.exec("zab");
  if (m !== null) {
    const ks: string[] = [];
    for (const k in m) ks.push(k);
    out.push(ks.join(","));
    out.push(Object.keys(m).join(","));
    const ind = m.indices;
    if (ind !== undefined) {
      const ik: string[] = [];
      for (const k in ind) ik.push(k);
      out.push(ik.join(","));
      out.push(Object.keys(ind).join(","));
    }
  }
  for (const it of "a1b2".matchAll(/(?<d>\d)/g)) {
    const ks: string[] = [];
    for (const k in it) ks.push(k);
    out.push(ks.join(","));
  }
  const n = /q/.exec("q");
  if (n !== null) out.push(Object.entries(n).length + ":" + Object.values(n).length);
  return out.join("|");
}
