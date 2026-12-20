// J105-MA3: integer-like keys in an object literal. Node lists array-index keys first, ascending,
// then the other string keys in insertion order; a read by key needs no order.
const codes: Record<string, string> = {
  b: "bee",
  "10": "ten",
  a: "ay",
  "2": "two",
  "0": "\0",
  "01": "not an index",
  "4294967295": "not an index either",
};

function local(n: number): Record<string, number> {
  const o: Record<string, number> = { z: n, "7": n + 1, y: n + 2, "3": n + 3 };
  return o;
}

export function probe(): string {
  const o = local(1);
  const keys: string[] = [];
  for (const k of Object.keys(codes)) {
    keys.push(k);
  }
  return JSON.stringify([
    Object.keys(codes),
    Object.values(codes),
    keys,
    codes["0"] === "\0",
    codes["2"],
    codes["01"],
    JSON.stringify(codes),
    Object.entries(o),
    JSON.stringify({ ...o, "1": 0 }),
    Object.keys(Object.assign({}, o, { "5": 5 })),
    o["7"],
  ]);
}
