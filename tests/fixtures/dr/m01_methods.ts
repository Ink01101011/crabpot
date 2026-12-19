function re(p: string, f: string): RegExp {
  return new RegExp(p, f);
}

function matchAll(p: string, f: string, s: string): (string | number)[][] {
  const out: (string | number)[][] = [];
  for (const m of s.matchAll(re(p, f))) {
    out.push([m[0], m[1] as string, m.index as number]);
  }
  return out;
}

function matchAllThrows(p: string, f: string, s: string): string {
  try {
    const all = [...s.matchAll(re(p, f))];
    if (all.length > 99) return "many";
    return "no error";
  } catch (e) {
    return (e as Error).name;
  }
}

function matchOnce(p: string, f: string, s: string): unknown {
  const m = s.match(re(p, f));
  return m === null ? null : [[...m], m.index, m.input];
}

function matchNamed(p: string, f: string, s: string): unknown {
  const m = s.match(re(p, f));
  if (m === null) return null;
  return [
    m[0],
    m.index,
    m.groups,
    (m as any).indices,
    (m as any).indices.groups,
  ];
}

function lastIndexState(p: string, s: string): unknown {
  const r = re(p, "g");
  r.exec(s);
  r.exec(s);
  const replaced = s.replace(r, "b");
  const again = r.exec(s);
  return [replaced, again === null ? null : again.index];
}

export function probe(): string {
  const out: unknown[] = [];
  out.push("a1b2".match(re("\\d", "g")));
  out.push(matchOnce("(\\d)", "", "a1b2"));
  out.push("a1b2".match(re("x", "g")));
  out.push(matchAll("(\\d)", "g", "a1b2"));
  out.push(matchAllThrows("\\d", "", "a1b2"));
  out.push("a-b-c".replace(re("-", "g"), "+"), "a-b-c".replace(re("-", ""), "+"));
  out.push(JSON.stringify("😀".replace(re("", "gu"), "-")));
  out.push(JSON.stringify("😀".replace(re("", "g"), "-")));
  out.push("abxd".replace(re("x*", "g"), "-"));
  out.push(JSON.stringify("😀".split(re("", "u"))));
  out.push(JSON.stringify("😀".split(re("", ""))));
  out.push("a,b;c".split(re("[,;]", "")), "a1b".split(re("(\\d)", "")));
  out.push("aXbx".split(re("x", "i")));
  out.push(matchNamed("(?<y>\\d{4})-(?<m>\\d{2})", "d", "x2026-12"));
  out.push("aaa".match(re("a", "gy")), "baa".match(re("a", "gy")));
  out.push(lastIndexState("a", "aaa"));
  out.push("a-b-c".replaceAll(re("-", "g"), "+"));
  return JSON.stringify(out);
}
