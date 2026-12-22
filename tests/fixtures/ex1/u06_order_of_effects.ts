// J105-EX1 row 1: an update of an element on the right of `&&`: the receiver, then the key, each
// evaluated once and before the read, as JS evaluates them.
export function probe(): string {
  const log: string[] = [];
  const o: any = { a: 1, b: "4" };
  const obj = () => {
    log.push("obj");
    return o;
  };
  const key = (k: string) => {
    log.push("key:" + k);
    return k;
  };
  const ok: any = true;
  const r1 = ok && obj()[key("a")]++;
  const r2 = ok && ++obj()[key("b")];
  const r3 = !ok && obj()[key("a")]++;
  const xs = [10, 20];
  let i = 0;
  const r4 = ok && xs[i++]--;
  return [r1, r2, r3, r4, o.a, o.b, typeof o.b, xs.join("/"), i, log.join(">")].join(",");
}
