// J105-EX1 row 3: an array pattern nested in an object pattern: iterated as any array pattern;
// what does not iterate is V8's TypeError worded with the object pattern's source text when the
// array pattern is a property of the assignment's own pattern, by the value's kind deeper or with
// a default.
export function probe(): string {
  const t = (f: () => void) => {
    try {
      f();
      return "ok";
    } catch (e: any) {
      return e.constructor.name + ": " + e.message;
    }
  };
  let a: any;
  let b: any;
  let c: any;
  const s: any = { a: null };
  const su: any = {};
  const s5: any = { a: 5 };
  const so: any = { a: {} };
  const o: any = { v: s };
  const deep: any = { a: { b: null } };
  ({ a: [b, c = "dc"], x: a = "dx" } = { a: ["B"] } as any);
  const ok = [b, c, a].join("/");
  return [
    ok,
    t(() => {
      ({ a: [b] } = s);
    }),
    t(() => {
      ({ a: [b] } = su);
    }),
    t(() => {
      ({ a: [b] } = s5);
    }),
    t(() => {
      ({ a: [b] } = so);
    }),
    t(() => {
      ({ a: [b] } = o.v);
    }),
    t(() => {
      ({ a: { b: [a] } } = deep);
    }),
    t(() => {
      ({ a: [b] = 3 } = s);
    }),
    t(() => {
      ({ a: [b, ...c] } = s5);
    }),
  ].join(" | ");
}
