// J105-DTX (DTR m2): JSON.stringify with a replacer or an indent calls a Date's toJSON first, as the plain path does
// (DTR probe p24, plus a replacer that sees the toJSON answer).
export function probe(): void {
  const d = new Date(Date.UTC(2026, 11, 21, 10, 0, 0, 5));
  console.log(JSON.stringify({ a: [d, { b: d }] }, null, 2));
  const back = JSON.parse(JSON.stringify({ d }));
  console.log(typeof back.d, back.d);
  console.log(JSON.stringify({ e: new Date(NaN) }));
  console.log(JSON.stringify({ e: new Date(NaN), f: [new Date(0)] }, null, "\t"));
  console.log(String(d.toJSON()), d.toISOString());
  console.log(JSON.stringify(d, null, 1));
  console.log(JSON.stringify({ d, n: 1 }, (k: string, v: unknown) => (typeof v === "string" ? "<" + k + ":" + v + ">" : v)));
  console.log(JSON.stringify([d], (k: string, v: unknown) => (k === "0" ? typeof v : v), 2));
}
