// Class members that NFKC folds: two fields, a method beside a field, and a static pair.
class Box {
  ﬁx = 1;
  fix = 2;
  ｇet(): number { return 3; }
  get2(): number { return this.ﬁx * 10 + this.fix; }
  static ſ = "long";
  static s = "short";
}
export function probe(): string {
  const b = new Box();
  return JSON.stringify([b.ﬁx, b.fix, b.ｇet(), b.get2(), Box.ſ, Box.s, Object.keys(b)]);
}
