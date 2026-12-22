// J105-NGX (driver gate, semver `new SemVer(v)` answering `v`): a value returned from the constructor of a
// class that extends no other is what `new` answers when it is an object; `this` and a primitive leave the
// instance. A `catch` does not take the return; a `finally` runs.
const log: string[] = [];
class Version {
  raw: string;
  constructor(v: unknown) {
    if (v instanceof Version) {
      return v;
    }
    if (typeof v === "object" && v !== null) {
      return { wrapped: true };
    }
    if (v === "this") {
      return this;
    }
    if (v === "prim") {
      this.raw = "prim";
      return 5 as unknown as Version;
    }
    if (v === "again") {
      return new Version("inner");
    }
    try {
      if (v === "try") {
        return new Version("from-try");
      }
    } catch (e) {
      log.push("caught");
    } finally {
      log.push(`finally ${String(v)}`);
    }
    this.raw = String(v);
  }
  static of(v: unknown): Version {
    return new Version(v);
  }
}
export function probe(): void {
  const a = new Version("1.2.3");
  const b = new Version(a);
  console.log(a === b, b.raw, b instanceof Version);
  const c = new Version({}) as unknown as { wrapped: boolean };
  console.log(c.wrapped, c instanceof Version);
  console.log(new Version("this").raw, new Version("prim").raw);
  console.log(new Version("again").raw);
  const t = new Version("try");
  console.log(t.raw, log.join(","));
  // J105-NGX (merge of FM #91): the class as a value, a static method, a dynamic `new`, instanceof and constructor.
  const V = Version;
  const d = new (a.constructor)(a);
  console.log(d === a, V === Version, Version.of(a) === a, typeof V, V.name);
  console.log(a instanceof Object, a.constructor === Version, (c as object) instanceof Object, c.constructor === Object);
}
