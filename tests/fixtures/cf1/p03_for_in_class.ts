// J105-CF1: for-in over a class instance: its own fields in the order they were made, no
// methods.
class Base {
  a: number;
  b: string;
  constructor(late: boolean) {
    if (late) {
      this.b = "y";
      this.a = 2;
    } else {
      this.a = 1;
      this.b = "x";
    }
  }
  method(): number {
    return this.a;
  }
}

export function probe(): string {
  const out: string[] = [];
  for (const k in new Base(false)) {
    out.push(k);
  }
  out.push("|");
  for (const k in new Base(true)) {
    out.push(k);
  }
  return JSON.stringify(out);
}
