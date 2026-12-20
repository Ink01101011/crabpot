function mk(n: number, f: string | undefined): RegExp {
  return f === undefined ? new RegExp(`a{${n}}`) : new RegExp(`a{${n}}`, f);
}

function mk2(n: number, m: number): RegExp {
  return new RegExp(`(b){${n},${m}}c`);
}

function row(n: number, f: string | undefined, s: string): unknown {
  const r = mk(n, f);
  const first = r.exec(s);
  r.lastIndex = 0;
  const g = r.flags.includes("g");
  return {
    test: r.test(s),
    exec: first === null ? null : [[...first], first.index],
    replace: s.replace(r, "<$&>"),
    search: s.search(r),
    split: s.split(r),
    match: s.match(r),
    all: g ? [...s.matchAll(r)].map((m) => [m[0], m.index]) : "n/a",
    li: r.lastIndex,
    source: r.source,
    flags: r.flags,
    str: String(r),
    type: typeof r,
  };
}

export function probe(): string {
  const out: unknown[] = [];
  for (const n of [0, 1, 2, 3, 12, 65535]) {
    for (const f of [undefined, "g", "i", "gi", "y", "m", "s", "d"]) {
      for (const s of ["aaa", "AAAA", "baab", "", "aaaaaaaaaaaaaaaaa"]) {
        out.push(row(n, f, s));
      }
    }
  }
  const r2 = mk2(1, 3);
  out.push([r2.test("bbbc"), r2.exec("xbbc"), "abc".replace(r2, "-"), r2.source]);
  const r3 = mk(2, "g");
  out.push([r3.test("aaaa"), r3.lastIndex, r3.test("aaaa"), r3.lastIndex, r3.test("aaaa"), r3.lastIndex]);
  const key = new Set<RegExp>([mk(1, undefined), mk(1, undefined)]);
  out.push(key.size);
  return JSON.stringify(out);
}
