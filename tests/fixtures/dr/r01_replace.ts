function re(p: string, f: string): RegExp {
  return new RegExp(p, f);
}

function t(f: () => unknown): unknown {
  try {
    return f();
  } catch (e) {
    return "E:" + (e as Error).name + ":" + (e as Error).message;
  }
}

function tag(m: string): string {
  return "<" + m + ">";
}

function lastTwo(m: string, p: string, q: string): string {
  return m + "|" + String(p) + "|" + String(q);
}

function dollars(): unknown[] {
  const out: unknown[] = [];
  const s = "abc";
  out.push(s.replace(/(b)/, "[$1]"), s.replace(/(b)/, "[$&$`$'$$]"));
  out.push(s.replace(/(b)/, "$0|$00|$01|$10|$11|$2|$<n>|$<|$"));
  out.push(s.replace(/(b)/, "$"), s.replace(/b/, "$1$&"));
  out.push("xyz".replace(re("(?<a>x)(?<b>q)?", ""), "[$<a>|$<b>|$<c>|$<a|$<]"));
  out.push("xyz".replace(re("(?<a>x)", ""), "$<"), "xyz".replace(re("(x)", ""), "$<a>"));
  out.push("abcdefghijkl".replace(re("(a)(b)(c)(d)(e)(f)(g)(h)(i)(j)(k)", ""), "$10|$11|$12|$1$0|$01|$001"));
  out.push("abcdefghi".replace(re("(a)(b)(c)(d)(e)(f)(g)(h)(i)", ""), "$10|$11|$19|$90"));
  out.push("aXbX".replace(re("x", "gi"), "$&$&"), "aXbX".replaceAll(re("x", "gi"), "[$`]"));
  out.push("aXbX".replaceAll(re("x", "gi"), "[$']"));
  out.push("a-b".replace("-", "$&$&$`$'$$$1$<x>"), "a-b".replaceAll("-", "($&)"));
  out.push("aaa".replaceAll("a", "$`|"), "abc".replaceAll("", "$&-$'"));
  out.push("😀a😀".replace(re(".", "gu"), "[$&]"), "😀a".replace(re(".", "g"), "[$&]"));
  out.push("😀".replace(re("", "gu"), "($`|$')"), "😀".replace(re("", "g"), "($`|$')"));
  out.push("ab".replace(re("(a)|(b)", "g"), "[$1,$2]"));
  out.push("2026-12".replace(re("(?<y>\\d+)-(?<m>\\d+)", "d"), "$<m>/$<y>/$1"));
  return out;
}

function echo(...a: unknown[]): string {
  return a
    .map((x) => (x === undefined ? "U" : typeof x === "object" ? JSON.stringify(Object.entries(x as object)) : JSON.stringify(x)))
    .join("|");
}

function replacers(): unknown[] {
  const out: unknown[] = [];
  out.push("abc".replace(/(b)/, (m, p1, off, str) => echo(m, p1, off, str)));
  out.push("abc".replace(/(b)|(z)/g, (m, p1, p2, off, str) => echo(m, p1, p2, off, str)));
  out.push("abc".replace(re("(?<x>b)(?<y>z)?", ""), (...a) => echo(...a)));
  out.push("abc".replace(re("(?<x>b)(?<y>z)?", "d"), (...a) => echo(...a)));
  out.push("abc".replace(re("b", "g"), (...a) => echo(...a)));
  out.push("abcb".replaceAll("b", (...a) => echo(...a)));
  out.push("abcb".replace("b", (...a) => echo(...a)));
  out.push("abc".replaceAll("", (...a) => echo(...a)));
  out.push("a😀b".replace(re(".", "gu"), (m, off) => "<" + m + off + ">"));
  out.push("a😀b".replace(re(".", "g"), (m, off) => "<" + off + ">"));
  out.push("abc".replace(/b/, tag), "abcb".replace(/b/g, tag), "abc".replace("b", tag));
  out.push("abc".replace(/(b)(c)/, lastTwo), "abc".replace(/(b)/, lastTwo));
  out.push("abc".replace(/b/, () => 1.5 as unknown as string), "abc".replace(/b/, () => undefined as unknown as string));
  out.push("abc".replace(/b/g, () => null as unknown as string), "abc".replace(/b/, () => ({}) as unknown as string));
  out.push("abc".replace(/b/, () => [1, 2] as unknown as string), "abc".replace("b", () => true as unknown as string));
  out.push("abc".replace(/b/, () => "$&$1"), "abc".replace(re("b", "g"), (m, off) => String(off) + "$&"));
  out.push("abc".replace(/b/, 12 as unknown as string), "abc".replace(/b/, undefined as unknown as string));
  out.push("abc".replace(/b/, null as unknown as string), "abc".replace("b", [1, 2] as unknown as string));
  out.push("abc".replace(/b/, { a: 1 } as unknown as string), "abc".replace("b", true as unknown as string));
  out.push("aaa".replace(re("a", "g"), (m, off) => String((off as number) * 2)));
  out.push("Hello World".replace(/(\w+) (\w+)/, (m, a, b) => b + " " + a));
  out.push("a-b_c".replace(/[-_](\w)/g, (m, c) => (c as string).toUpperCase()));
  out.push("😀x".replace(re("(?<e>\\u{1F600})", "u"), (m, e, off, str, g) => echo(m, e, off, str, g)));
  return out;
}

function throwing(): unknown[] {
  const out: unknown[] = [];
  out.push(t(() => "abc".replace(/b/, () => { throw new RangeError("boom"); })));
  out.push(t(() => "abcb".replaceAll(re("b", "g"), () => { throw new TypeError("again"); })));
  let calls = 0;
  out.push(t(() => "abcb".replace(re("b", "g"), () => { calls++; if (calls === 2) throw new Error("second"); return "-"; })), calls);
  out.push(t(() => "abc".replaceAll(re("b", ""), "x")), t(() => "abc".replaceAll(re("b", "g"), "x")));
  return out;
}

function state(): unknown[] {
  const out: unknown[] = [];
  // The replacer runs after every match is found: it cannot change which they are, but what it
  // writes to lastIndex stays.
  let r = re("a", "g");
  let n = 0;
  out.push("aaaa".replace(r, () => { n++; r.lastIndex = 1; return String(n); }), r.lastIndex, n);
  r = re("a", "g");
  out.push("aaaa".replace(r, () => { r.exec("aaaa"); return "x"; }), r.lastIndex);
  r = re("a", "gy");
  out.push("aaba".replace(r, () => { r.lastIndex = 3; return "x"; }), r.lastIndex);
  r = re("a", "y");
  r.lastIndex = 2;
  out.push("aaba".replace(r, "x"), r.lastIndex);
  r = re("a", "");
  r.lastIndex = 3;
  out.push("aaba".replace(r, () => { r.lastIndex = 7; return "x"; }), r.lastIndex);
  // A replacer that reassigns the subject variable cannot change the string being replaced.
  let subject = "abab";
  out.push(subject.replace(re("b", "g"), (m, off) => { subject = subject + "!"; return String(off); }), subject);
  let u = "ab";
  out.push(u.replace(re("a", ""), () => { u = "zz"; return "q"; }), u);
  // A replacer that replaces with the same regex again.
  const g = re("b", "g");
  out.push("abab".replace(g, () => "abab".replace(g, "-")), g.lastIndex);
  return out;
}

function lazy(): unknown[] {
  const out: unknown[] = [];
  const s = "a1b22c333";
  const r = re("\\d+", "g");
  const seen: unknown[] = [];
  for (const m of s.matchAll(r)) {
    seen.push([m[0], m.index, r.lastIndex]);
    if (m[0] === "22") break;
  }
  out.push(seen, r.lastIndex);
  r.lastIndex = 3;
  out.push([...s.matchAll(r)].map((m) => m.index), r.lastIndex);
  r.lastIndex = 0;
  out.push([...s.matchAll(r)].length, r.lastIndex);
  const all: unknown[] = [];
  for (const m of s.matchAll(re("(?<d>\\d)", "g"))) {
    all.push([m[0], m.groups]);
    if (all.length === 2) break;
  }
  out.push(all);
  const empty: number[] = [];
  for (const m of "😀x".matchAll(re("", "gu"))) empty.push(m.index as number);
  const empty2: number[] = [];
  for (const m of "😀x".matchAll(re("", "g"))) empty2.push(m.index as number);
  out.push(empty, empty2);
  out.push(t(() => [..."abc".matchAll(re("b", ""))]));
  out.push(t(() => { for (const m of "abc".matchAll(re("b", ""))) return m[0]; return null; }));
  let steps = 0;
  const lazyRe = re("a", "g");
  for (const m of "aaaa".matchAll(lazyRe)) {
    steps++;
    lazyRe.lastIndex = 0;
    if (steps === 3) break;
  }
  out.push(steps, lazyRe.lastIndex);
  return out;
}

export function probe(): string {
  return JSON.stringify([dollars(), replacers(), throwing(), state(), lazy()], (k, v) => (v === undefined ? "U" : v));
}
