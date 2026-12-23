function make() {
  const r = /a+/g;
  r.state = { n: 1 };
  return r;
}
export function probe() {
  const r = make();
  const out = [r.state.n, String(r.other), String(Object.hasOwn(r, "lastIndex"))];
  out.push(String(delete r.state), String(r.state), String(Object.keys(r).length), JSON.stringify(r), String(r.test("baa")));
  r.state = 2;
  r[7] = "x";
  out.push(String(r.state), r[7]);
  return out.join("|");
}
