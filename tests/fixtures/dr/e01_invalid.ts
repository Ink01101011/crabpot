// DR13: invalid dynamic patterns from table M's corpus cases (patterns arrive as parameters).
const CASES: string[][] = [
  ["(", "u"],
  [")", "u"],
  ["a**", "u"],
  ["(?<=a)?", "u"],
  ["a{1", "u"],
  ["a{2,1}", "u"],
  ["{", "u"],
  ["[b-a]", "u"],
  ["[a", "u"],
  ["[\\d-a]", "u"],
  ["\\-", "u"],
  ["\\c", "u"],
  ["\\01", "u"],
  ["(?<1>a)", "u"],
  ["(?<n>a)(?<n>b)", "u"],
  ["\\k", "u"],
  ["(?<n>a)\\k<m>", "u"],
  ["(?", "u"],
  ["(?-:a)", "u"],
  ["(?ii:a)", "u"],
  ["\\", "u"],
  ["a/(", ""],
  ["(?<n>a)\\k<m>)", "u"],
  ["$+", "u"],
  ["(?=a)*", "u"],
  ["a{,2}", "u"],
  ["a{2,1}(", "u"],
  ["}", "u"],
  ["[b-a](", "u"],
  ["\\n_[?\\u0041\\x41\\w0", ""],
];

function attempt(p: string, f: string): unknown {
  try {
    new RegExp(p, f);
    return "no error";
  } catch (e) {
    return [(e as Error).name, e instanceof SyntaxError, (e as Error).message];
  }
}

function asString(p: string, f: string): string {
  try {
    new RegExp(p, f);
    return "no error";
  } catch (e) {
    return String(e);
  }
}

export function probe(): string {
  const out: unknown[] = [];
  for (const c of CASES) {
    out.push(attempt(c[0], c[1]));
  }
  for (const i of [0, 4, 9, 14, 19]) {
    out.push(asString(CASES[i][0], CASES[i][1]));
  }
  return JSON.stringify(out);
}
