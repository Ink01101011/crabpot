// J105-EX1 row 3: an object rest after named and computed keys; a numeric and a quoted key.
export function probe(): string {
  let a: any;
  let b: any;
  let r: any;
  const k = "two";
  ({ a, [k]: b, ...r } = { a: 1, two: 2, z: 26, "q-r": 0 } as any);
  let c: any;
  let d: any;
  let e: any;
  ({ 0: c, length: d, [1]: e } = ["zero", "one"]);
  let f: any;
  ({ "q-r": f } = { "q-r": "qr" } as any);
  return [a, b, JSON.stringify(r), c, d, e, f].join(",");
}
