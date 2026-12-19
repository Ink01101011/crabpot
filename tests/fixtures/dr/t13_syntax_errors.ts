// DR-T13 (AT2): `new RegExp(pattern, flags)` throws what Node throws: a catchable SyntaxError, with
// Node's message, for one pattern of every table-M reason, the flag errors, and the accepted forms.
const CASES: [string, string][] = [
  ["(", "u"],
  [")", "u"],
  ["a**", "u"],
  ["(?<=a)?", "u"],
  ["a{1", "u"],
  ["{", "u"],
  ["a{2,1}", "u"],
  ["[b-a]", "u"],
  ["[a", "u"],
  ["[\\d-a]", "u"],
  ["\\-", "u"],
  ["\\c", "u"],
  ["\\01", "u"],
  ["(?<1>a)", "u"],
  ["\\k", "u"],
  ["(?<n>a)(?<n>b)", "u"],
  ["(?<n>a)\\k<m>", "u"],
  ["(?", "u"],
  ["(?-:a)", "u"],
  ["(?ii:a)", "u"],
  ["\\", "u"],
  ["a", "gg"],
  ["a", "x"],
  ["a", "uv"],
  ["(?i)a", ""],
  ["(?i:a)", ""],
  ["a", ""],
];

export function probe(): string {
  const out: string[] = [];
  for (const [p, f] of CASES) {
    try {
      const r = new RegExp(p, f);
      out.push("ok:" + r.flags + ":" + (r instanceof RegExp));
    } catch (e) {
      const err = e as Error;
      out.push(err.name + ":" + (e instanceof SyntaxError) + ":" + (e instanceof Error) + ":" + err.message);
    }
  }
  return JSON.stringify(out);
}
