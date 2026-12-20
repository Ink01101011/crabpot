// DR13: dynamic patterns with every flag in scope, singly and combined.
const FLAGS: string[] = [
  "d", "g", "i", "m", "s", "u", "y",
  "gu", "gi", "gm", "gs", "gy", "gd", "iu", "mu", "su", "yu", "du", "gimsuy", "dgimsuy",
];

const PAIRS: string[][] = [
  ["a.", "xA\nb"],
  ["^b", "a\nb"],
  ["(?<n>\\w)", "é1"],
  ["", "😀"],
];

function runTwice(p: string, f: string, s: string): unknown[] {
  const r = new RegExp(p, f);
  const out: unknown[] = [r.flags];
  for (let k = 0; k < 2; k++) {
    const m = r.exec(s);
    if (m === null) {
      out.push(null);
    } else {
      out.push([[...m], m.index, m.groups, (m as any).indices]);
    }
    out.push(r.lastIndex);
  }
  return out;
}

export function probe(): string {
  const out: unknown[] = [];
  for (const f of FLAGS) {
    for (const pair of PAIRS) {
      out.push([f, pair[0], runTwice(pair[0], f, pair[1])]);
    }
  }
  return JSON.stringify(out);
}
