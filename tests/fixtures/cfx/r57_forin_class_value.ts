// for-in over a class (its constructor) that has methods only, and over a plain function.
class C {
  m(): number { return 1; }
  static s(): number { return 2; }
}
function fn(): number { return 3; }
export function probe(): string {
  const r: string[] = [];
  for (const k in fn) r.push(k);
  r.push("|");
  for (const k in C) r.push(k);
  return r.join(",");
}
