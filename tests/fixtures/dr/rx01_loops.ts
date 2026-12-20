// J105-RX1: the fast path's whole-loop shortcuts (a `g` loop by `finditer` / `findall` up to its
// first empty match, `test` / `exec` of a pattern without `g`, a `str` replacement searched first)
// answer as the step-by-step loop does.
function re(p: string, f: string): RegExp {
  return new RegExp(p, f);
}

function spans(p: string, f: string, s: string): (string | number)[][] {
  const out: (string | number)[][] = [];
  for (const m of s.matchAll(re(p, f))) {
    out.push([m[0], m.index as number]);
  }
  return out;
}

function quiet(p: string, f: string, s: string): unknown[] {
  const r = re(p, f);
  r.lastIndex = 3;
  const hit = r.test(s);
  const m = r.exec(s);
  return [hit, m === null ? null : [m[0], m.index], r.lastIndex];
}

export function probe(): string {
  const out: unknown[] = [];
  out.push("ab cd ef".match(re("[a-z]+", "g")));
  out.push("aab aab".match(re("a*", "g")));
  out.push("xa xb".match(re("a|", "g")));
  out.push("k1=v1;k2=v2".match(re("(\\w)(\\d)", "g")));
  out.push(JSON.stringify("a\ud83d\ude00b\ud83dc".match(re("[a-z]+", "gu"))));
  out.push(JSON.stringify("\ud83d\ude00\ud83d\ude00".match(re("(?:)", "gu"))));
  out.push(JSON.stringify("\ud83d\ude00x\ude00".match(re("[^x]", "g"))));
  out.push("one two".match(re("Z+", "g")));
  out.push(spans("\\d*", "g", "a1b22c"));
  out.push(spans("^\\*+|\\*+$", "g", "**x**"));
  out.push("a\r\nb\r\nc".replace(re("\\r\\n", "g"), "\n").split("\n"));
  out.push("plain text".replace(re("[\\u0000-\\u001f]+", "g"), " "));
  out.push("a\u0001\u0002b\u001fc".replace(re("[\\u0000-\\u001f]+", "g"), " "));
  out.push("abc".replace(re("x*", "g"), "-"), "abc".replace(re("x*", ""), "-"));
  out.push("aXbX".replace(re("x", "gi"), "$&$&"), "aXbX".replaceAll(re("x", "gi"), ""));
  out.push("**bold**".replace(re("^\\*+|\\*+$", "g"), ""));
  out.push(quiet("b", "", "abcb"), quiet("b", "g", "abcb"), quiet("^a", "", "abc"));
  out.push(re("^\\d{4}$", "").test(String(2026)), re("^(\\d{4})-(\\d{2})$", "").exec("2026-12"));
  return JSON.stringify(out);
}
