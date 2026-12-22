// J105-EX1 row 3: an object pattern given `null` / `undefined`: V8's TypeError, worded with the
// source text and the first key, or as the read of a first key that has a default.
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
  let r: any;
  const n: any = null;
  const u: any = undefined;
  const o: any = { v: null };
  return [
    t(() => {
      ({ a } = n);
    }),
    t(() => {
      ({ a } = o.v);
    }),
    t(() => {
      ({ a } = u);
    }),
    t(() => {
      ({ a = 1 } = n);
    }),
    t(() => {
      ({} = n);
    }),
    t(() => {
      ({ ...r } = n);
    }),
    t(() => {
      r = ({ a } = n);
    }),
    t(() => {
      ({ a: { b: r } } = { a: null } as any);
    }),
  ].join(" | ");
}
