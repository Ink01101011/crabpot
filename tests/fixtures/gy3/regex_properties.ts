export function probe(): string {
  const out: unknown[] = [];
  const re = /[\u0000-\u001f\\]|\p{Cf}/u;
  out.push(re.test("a\u200bb"), re.test("ab"), re.source, re.flags, String(re), re.lastIndex);
  out.push("Ab1 ก่ 𝒳y".match(/[\p{L}\p{Nd}_-]+/gu), "Ab-1".match(/[^\p{L}-]/u));
  out.push("Straße ÉCOLE".replace(/\p{Lu}/gu, (c) => "<" + c + ">"), "aB".replace(/\P{Lu}/giu, "x"), "aB".replace(/[^\p{Lu}]/giu, "x"));
  out.push(/^\p{Script=Thai}+$/u.test("ไทย"), /\p{scx=Deva}/u.test("\u0964"), /\p{Emoji_Presentation}/u.test("😀"), /\p{Any}/u.test("\ud800"), /[\P{Any}]/u.test("a"), /\P{Any}/u.test("a"), /[^\P{Any}]/u.test("a"));
  out.push("x=1;y=2".match(/(?<k>\p{L})=(?<v>\p{N})/u)!.groups!.v, /(?<=\p{Sc})\d+/u.exec("€42")![0]);
  const g = /\p{Lu}/gu; g.test("aBc"); out.push(g.lastIndex); const y = /\p{Lu}/uy; out.push(y.test("aB")); y.lastIndex = 1; out.push(y.test("aB"));
  for (const c of ["a", "É"]) { const r = /\p{Ll}/u; out.push(r.test(c)); }
  out.push(/\p{ASCII}{2,}/u.exec("éabc")![0], /\\p{2}/u.test("\\pp"), /\p{L}/.test("p{L}"), /[-\p{Nd}]+/u.exec("a-1-")![0], /[\p{Nd}-]+/u.exec("a-1-")![0], /[+--\p{Nd}]+/u.exec("a,1-")![0]);
  out.push(new RegExp(/a/u).test("a"), /\p{Lu}/u.source === "\\p{Lu}", /[\ud800\p{Nd}]/u.test("\ud800"), /[\p{Cs}\udc00]/u.test("\u{10000}"));
  return JSON.stringify(out);
}
