// J105-EX1 row 2: `this[k]` updated, compound-assigned, logically assigned and destructured into,
// as statements and as values; a getter-only member through `this[k]` is Node's TypeError.
class Bag {
  a = 1;
  b: any = "2";
  c: any = null;
  get g() {
    return 0;
  }
  run(): string {
    const out: any[] = [];
    (this as any)["a"]++;
    out.push((this as any)["a"]++, ++(this as any)["b"]);
    (this as any)["a"] += 10;
    out.push(((this as any)["b"] *= 2), ((this as any)["c"] ??= "C"), ((this as any)["c"] ||= "D"));
    ({ x: (this as any)["a"], y: (this as any)["b"] = "Y" } = { x: 7 } as any);
    out.push(this.a, this.b);
    try {
      (this as any)["g"]++;
      out.push("no");
    } catch (e: any) {
      out.push(e.constructor.name + ": " + e.message);
    }
    return out.join(",");
  }
}
export function probe(): string {
  return new Bag().run();
}
