// J105-EX1 perf fast paths: an object pattern over a source proven a plain object (no check, a
// static key read directly) and an array pattern of names over a source proven an array (read by
// index, the rest a slice), with an Object.prototype key the object owns, missing keys, short arrays, holes, a rest,
// a binding that is its own source, defaults lowered as exits, and nested patterns that do not
// iterate.
export function probe(): string {
  const t = (f: () => any) => {
    try {
      return String(f());
    } catch (e: any) {
      return e.constructor.name + ": " + e.message;
    }
  };
  let a: any;
  let b: any;
  let c: any;
  let r: any;
  const o = { a: 1, b: "two", n: null as any };
  ({ a, b, c = 0.5 + 0.5 } = o as any);
  const one = [a, b, c].join("/");
  const ts = { k: 1, valueOf: 2 };
  ({ valueOf: a, k: b, missing: c } = ts as any);
  const two = [a, b, typeof c].join("/");
  const xs = [1, 2, 3, 4];
  [a, , b, ...r] = xs;
  const three = [a, b, r.join("+"), r === xs].join("/");
  [a, b, c] = [9];
  const four = [a, b, c].join("/");
  let ys: any = [7, 8, 9];
  [a, ...ys] = ys;
  const five = [a, ys.join("+")].join("/");
  const s = { a: [1, 2], n: null as any };
  ({ a: [a, b] } = s);
  const six = [a, b].join("/");
  const seven = t(() => {
    ({ n: [a] } = s);
  });
  const eight = t(() => ([a, ...r] = []).length + String(a) + r.length);
  return [one, two, three, four, five, six, seven, eight].join(" | ");
}
