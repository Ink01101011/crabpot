// J105-EX1 row 3: an array rest element in an assignment pattern: a new array of every item left,
// after holes and defaults; from a string, a Map's entries and a short array; a member target.
export function probe(): string {
  let a: any;
  let r: any;
  [a, , ...r] = [1, 2, 3, 4];
  const out = [a, JSON.stringify(r)];
  const src = [5];
  let b: any;
  let c: any;
  const v = ([b = 0, ...c] = src);
  out.push(b, JSON.stringify(c), String(v === src));
  let s: any;
  [, ...s] = "x😀y";
  out.push(s.length, s[0].length);
  const m = new Map([["k", 1], ["j", 2]]);
  let e: any;
  const o: any = {};
  [e, ...o.rest] = m as any;
  out.push(JSON.stringify(e), JSON.stringify(o.rest));
  return out.join(",");
}
