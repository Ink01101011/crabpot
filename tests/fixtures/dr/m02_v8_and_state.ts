function re(p: string, f: string): RegExp {
  return new RegExp(p, f);
}

function indexOrNull(r: RegExp, s: string): number | null {
  const m = r.exec(s);
  return m === null ? null : m.index;
}

function matchAllKeepsOriginal(): unknown {
  const r = re("a", "g");
  r.exec("aaa");
  const n = [...("aaa".matchAll(r))].length;
  return [n, indexOrNull(r, "aaa")];
}

function matchResetsLastIndex(): unknown {
  const r = re("a", "g");
  r.exec("aaa");
  const found = "aaa".match(r);
  return [found === null ? null : found.length, indexOrNull(r, "aaa")];
}

function splitLeavesLastIndex(): unknown {
  const r = re("a", "g");
  r.exec("aaa");
  const parts = "bab".split(r);
  return [parts, indexOrNull(r, "aaa")];
}

function stickyReplace(): unknown {
  const r = re("a", "y");
  const out: string[] = [];
  out.push("aab".replace(r, "-"), "aab".replace(r, "-"), "aab".replace(r, "-"), "aab".replace(r, "-"));
  return out;
}

function replaceAllThrows(): string {
  try {
    "aa".replaceAll(re("a", ""), "b");
    return "no error";
  } catch (e) {
    return (e as Error).name + ": " + (e as Error).message;
  }
}

function matchAllDetail(): unknown {
  const out: unknown[] = [];
  for (const m of "a1b22".matchAll(re("(?<n>\\d+)", "dg"))) {
    out.push([m[0], m.index, (m as any).indices[0], (m as any).indices.groups.n]);
  }
  return out;
}

function optionalGroup(): unknown {
  const m = "ab".match(re("(a)(x)?(b)", "d")) as any;
  return [m.indices[0], m.indices[1], m.indices[2] === undefined, m.indices[3], m.indices.groups === undefined];
}

export function probe(): string {
  const out: unknown[] = [];
  const e = "😀";
  out.push(matchAllKeepsOriginal(), matchResetsLastIndex(), splitLeavesLastIndex(), stickyReplace());
  out.push(replaceAllThrows(), matchAllDetail(), optionalGroup());
  // V8's split of a regex without `y` is a plain search: under `u` a zero-width match may fall
  // inside a surrogate pair; with `y` it is the sticky algorithm of the spec.
  out.push(JSON.stringify(("a" + e + e + "b").split(re("(?<!.)", "u"))));
  out.push(JSON.stringify(("a" + e + e + "b").split(re("(?<!.)", "uy"))));
  out.push(JSON.stringify(("a" + e + e + "b").split(re("", "u"))));
  out.push(JSON.stringify(("a" + e + e + "b").split(re("\\B", "u"))));
  out.push(JSON.stringify((e + e).split(re("[^a]{1,2}$", "uy"))));
  out.push(JSON.stringify(("a" + e + "b").replace(re("(?=.)", "gu"), "-")));
  out.push(JSON.stringify((e + e).match(re("", "gu"))));
  out.push(JSON.stringify((e + e).match(re("", "g"))));
  return JSON.stringify(out);
}
