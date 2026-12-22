// J105-CFX2 cross (CF x CM): for-in and Object.keys over class instances whose members are inferred (untyped,
// first assigned in the constructor in source order, or later in a method), next to a declared field.
class Row {
  constructor() { this.b = 1; this.a = 2 }
}
class Late {
  d = 0;
  constructor(f: boolean) { if (f) { this.y = 2 } }
  late(): void { this.z = 3 }
}
function keysOf(o: any): string {
  const ks: string[] = [];
  for (const k in o) ks.push(k);
  return ks.join(",") + "/" + Object.keys(o).join(",");
}
export function probe(): string {
  const l = new Late(true); l.late();
  const m = new Late(false);
  const n = new Late(false); n.late();
  return [keysOf(new Row()), keysOf(l), keysOf(m), keysOf(n)].join(" | ");
}
