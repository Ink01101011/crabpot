// J105-EX1 row 3: array patterns: a swap, holes, a short source, a string by code point, and an
// array pattern as a value.
export function probe(): string {
  let a: any = 1;
  let b: any = 2;
  [a, b] = [b, a];
  let c: any;
  let d: any;
  [, c, , d] = [10, 20, 30];
  let e: any;
  let f: any;
  [e, f] = "a😀";
  const out = [a, b, c, d, e, f.length];
  let g: any;
  const v = ([g] = [7, 8]);
  out.push(g, v.length);
  return out.map((x) => String(x)).join(",");
}
