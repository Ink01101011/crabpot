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
}
