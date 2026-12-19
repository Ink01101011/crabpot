// DR-T14F1 (C1): group names outside the BMP, as a literal, spelled with `\u{...}` and with a
// surrogate pair escape, in `$<name>`, `\k<name>`, `groups`, `indices.groups` and a replacer.
function rep(p: string, f: string, s: string, t: string): string {
  return s.replace(new RegExp(p, f), t);
}

function repAll(p: string, f: string, s: string, t: string): string {
  try {
    return s.replaceAll(new RegExp(p, f), t);
  } catch (e) {
    return (e as Error).name;
  }
}

function groupsOf(p: string, f: string, s: string): unknown {
  const m = new RegExp(p, f).exec(s);
  if (m === null) return null;
  return [m.groups, (m as any).indices === undefined ? null : (m as any).indices.groups];
}

function fn(p: string, f: string, s: string): string {
  return s.replace(new RegExp(p, f), (...args: any[]) => {
    const g = args[args.length - 1];
    return JSON.stringify(g);
  });
}

function build(p: string, f: string): string {
  try {
    new RegExp(p, f);
    return "ok";
  } catch (e) {
    return (e as Error).name + ":" + (e as Error).message;
  }
}

export function probe(): string {
  const out: unknown[] = [];
  out.push("abc".replace(/(?<𝒜>b)/gu, "$<𝒜>$<𝒜>"));
  out.push("abc".replace(/(?<𝒜>b)/u, "d$<𝒜>$`"));
  out.push("abc".replace(/(?<𝒜>b)/, "[$<𝒜>]"));
  out.push("abc".replace(/(?<$𐒤>b)/gu, "$'$<$𐒤>d"));
  const names = ["𝒜", "\\u{1D49C}", "\\uD835\\uDC9C", "a𝒜", "𝒜é", "$𐒤"];
  const tmpl = ["$<𝒜>", "$<a𝒜>", "$<𝒜é>", "$<$𐒤>", "$<𝒜", "$<>", "$<x>", "$<\u{1D49C}>", "$<\ud835\udc9c>", "[$<𝒜>]$&"];
  for (const f of ["", "u", "g", "gu", "d", "dgu"]) {
    for (const n of names) {
      out.push(groupsOf("(?<" + n + ">b)", f, "abc"));
      out.push(groupsOf("(?<" + n + ">b)\\k<" + n + ">", f, "abbc"));
      out.push(build("(?<" + n + ">b)(?<" + n + ">c)", f));
      out.push(build("(?<" + n + ">b)|(?<" + n + ">c)", f));
      out.push(fn("(?<" + n + ">b)", f, "abc"));
      for (const t of tmpl) {
        out.push(rep("(?<" + n + ">b)", f, "abc", t));
        out.push(repAll("(?<" + n + ">b)", f, "abcb", t));
      }
    }
  }
  out.push(build("(?<𝒜>b)\\k<\\u{1D49C}>", "u"), build("(?<𝒜>b)\\k<\\uD835\\uDC9C>", ""), build("\\k<𝒜>(?<𝒜>b)", ""));
  out.push(build("(?<\\u{1D49C}>b)\\k<𝒜>", ""), build("(?<\\ud835>b)", ""), build("(?<\\ud835\\udc9c>b)", "u"));
  return JSON.stringify(out);
}
