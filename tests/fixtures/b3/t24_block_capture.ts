// J105-CP1: a name declared in two blocks of one function, read from a thunk (`&&`, `||`, `??`
// right sides) or from a closure over a block `const`.

function lessThan(a: number, b: number): boolean {
  return a < b;
}

function runLength(xs: number[]): number {
  const n = xs.length;
  if (n < 2) return n;
  let k: number;
  if (lessThan(xs[1]!, xs[0]!)) {
    let i = 2;
    while (i < n && lessThan(xs[i]!, xs[i - 1]!)) i += 1;
    k = -i;
  } else {
    let i = 2;
    while (i < n && !lessThan(xs[i]!, xs[i - 1]!)) i += 1;
    k = i;
  }
  return k;
}

function lookup(table: Record<string, number>, keys: string[]): string {
  const out: string[] = [];
  for (const key of keys) {
    if (key.startsWith("!")) {
      const item = table[key.slice(1)];
      out.push(String(item === undefined || item > 1));
    } else {
      const item = table[key];
      out.push(String(item ?? (key.length > 0 && key)));
    }
  }
  return out.join(",");
}

function laterCalls(mode: number): string {
  const calls: Array<() => string> = [];
  if (mode > 0) {
    const label = "first" + mode;
    calls.push(() => label);
    const tags: string[] = [];
    [1, 2].forEach((n) => tags.push(label + n));
    calls.push(() => tags.join("+"));
  }
  if (mode > 1) {
    const label = "second";
    calls.push(() => label.toUpperCase());
  }
  let label = "outer";
  label = label + "!";
  return calls.map((f) => f()).join(",") + "|" + label;
}

function caseClosures(kind: string): string {
  const parts: string[] = [];
  switch (kind) {
    case "list": {
      const sep = ";";
      ["a", "b"].forEach((x) => parts.push(x + sep));
      break;
    }
    case "pair": {
      const sep = "=";
      const join = (a: string, b: string): string => a + sep + b;
      parts.push(join("k", "v"));
      break;
    }
    default: {
      const sep = "?";
      parts.push(sep);
    }
  }
  return parts.join("");
}

function nested(n: number): string {
  const makers: Array<() => () => string> = [];
  if (n > 0) {
    const base = "b" + n;
    makers.push(() => () => base + "*");
  }
  {
    const base = "c";
    makers.push(() => {
      const inner = (): string => base + base;
      return inner;
    });
  }
  const out: string[] = [];
  for (const m of makers) {
    const f = m();
    out.push(f());
  }
  return out.join(",");
}

export function probe(): string {
  return JSON.stringify([
    runLength([5, 4, 3, 9]),
    runLength([1, 2, 3, 0]),
    runLength([7]),
    lookup({ a: 1, b: 2 }, ["!a", "!b", "!c", "a", "z", ""]),
    laterCalls(0),
    laterCalls(1),
    laterCalls(2),
    caseClosures("list"),
    caseClosures("pair"),
    caseClosures("other"),
    nested(0),
    nested(3),
  ]);
}
