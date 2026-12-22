// J105-EX1 row 3: nested object and array patterns with defaults, evaluated in order (a default only
// where the read is `undefined`).
export function probe(): string {
  const log: string[] = [];
  const dflt = (v: any) => {
    log.push("d" + v);
    return v;
  };
  let a: any;
  let b: any;
  let c: any;
  let d: any;
  let e: any;
  ({ a: { b: a, c: b = dflt(2) }, d: { c, d = dflt(4) } = { c: dflt(3) } } = { a: { b: 1 } } as any);
  [e = dflt(5), [b] = [dflt(6)], { x: d } = { x: dflt(7) }] = [undefined, undefined];
  return [a, b, c, d, e, log.join(">")].join(",");
}
