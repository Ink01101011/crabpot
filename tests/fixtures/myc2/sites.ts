// J105-MYC2: a held operand keeps what its site asks of a plain name: the int-when-exact exit, a method call.
function array(n: number): string {
  let v = n * 0.5;
  const out: unknown[] = [v, (v = 7), v];
  return JSON.stringify(out) + String(out[0]);
}
function object(n: number): string {
  let v = n * 0.5;
  const out = { a: v, b: (v = 7), c: v };
  return JSON.stringify(out) + String(out.a);
}
function unknowns(n: number): string {
  const x = new Map([[1, 2]]);
  let v: unknown = n + 0.5;
  const out = [v, (v = x.clear())];
  return String(out[0]) + String(out[1]);
}
function method(n: number): string {
  let xs = [n];
  const first = xs;
  const len = xs.push((xs = [9, 9, 9]).length);
  return JSON.stringify([len, first, xs]);
}
function text(s: string): string {
  let t = s;
  return JSON.stringify([t.concat((t = "z")), t.startsWith((t = "z")), t.indexOf((t = "y")), t]);
}
function key(n: number): string {
  let i = 0;
  const xs = [n, n + 1, n + 2];
  return JSON.stringify([xs[i] + xs[(i = 2)], i, [i, i++, i, ++i, i]]);
}
function table(n: number): string {
  let m = new Map<string, number>([["a", n]]);
  const old = m;
  const r = m.set("b", (m = new Map()).size);
  return JSON.stringify([r === old, old.size, m.size]);
}
export function probe(): string {
  return [array(4), array(3), object(4), object(3), unknowns(0.5), unknowns(1), method(1), text("zy"), key(1), table(5)].join("\n");
}
