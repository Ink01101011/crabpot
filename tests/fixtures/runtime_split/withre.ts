// J105-HP3: a module that uses the RegExp engine (a literal, `new RegExp`, and the string methods
// that dispatch to it), so importing it loads the runtime's `_regex` submodule.
export function probe(): string[] {
  const out: string[] = [];
  const r = /a(b+)c/g;
  out.push("xabbcyabc".replace(r, "[$1]"));
  out.push(String("one two".search("two")));
  out.push(String(new RegExp("x+", "g").test("axxb")));
  out.push(String("a,b;c".split(/[,;]/).length));
  out.push(String(r.lastIndex));
  const m = /(?<y>\d{4})-(\d\d)/.exec("on 2026-12 ok");
  out.push(m === null ? "null" : m[0] + "|" + m.index);
  for (const hit of "a1b22".matchAll("\\d+")) {
    out.push(hit[0]);
  }
  out.push(String(/x/gi));
  return out;
}
