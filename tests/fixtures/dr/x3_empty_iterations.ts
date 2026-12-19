// DR-T12: the empty-iteration and repeated-capture patterns J103-UX3 refused, as literals and as
// templates. Pinned against Node in x3_empty_iterations.node.txt.

function lit0(s: string): string {
  return [s.replace(/(a*|b)+/, "<>"), JSON.stringify(s.match(/(a*|b)+/)), s.replace(/(a*|b)+/g, "<>"), JSON.stringify(s.split(/(a*|b)+/))].join(" || ");
}

function tpl0(s: string): string {
  return [s.replace(new RegExp(`(a*|b)+`), "<>"), JSON.stringify(s.match(new RegExp(`(a*|b)+`))), s.replace(new RegExp(`(a*|b)+`, "g"), "<>"), JSON.stringify(s.split(new RegExp(`(a*|b)+`)))].join(" || ");
}

function lit1(s: string): string {
  return [s.replace(/(a*)?/, "<>"), JSON.stringify(s.match(/(a*)?/)), s.replace(/(a*)?/g, "<>"), JSON.stringify(s.split(/(a*)?/))].join(" || ");
}

function tpl1(s: string): string {
  return [s.replace(new RegExp(`(a*)?`), "<>"), JSON.stringify(s.match(new RegExp(`(a*)?`))), s.replace(new RegExp(`(a*)?`, "g"), "<>"), JSON.stringify(s.split(new RegExp(`(a*)?`)))].join(" || ");
}

function lit2(s: string): string {
  return [s.replace(/(a*)+/, "<>"), JSON.stringify(s.match(/(a*)+/)), s.replace(/(a*)+/g, "<>"), JSON.stringify(s.split(/(a*)+/))].join(" || ");
}

function tpl2(s: string): string {
  return [s.replace(new RegExp(`(a*)+`), "<>"), JSON.stringify(s.match(new RegExp(`(a*)+`))), s.replace(new RegExp(`(a*)+`, "g"), "<>"), JSON.stringify(s.split(new RegExp(`(a*)+`)))].join(" || ");
}

function lit3(s: string): string {
  return [s.replace(/(a|b*)*c/, "<>"), JSON.stringify(s.match(/(a|b*)*c/)), s.replace(/(a|b*)*c/g, "<>"), JSON.stringify(s.split(/(a|b*)*c/))].join(" || ");
}

function tpl3(s: string): string {
  return [s.replace(new RegExp(`(a|b*)*c`), "<>"), JSON.stringify(s.match(new RegExp(`(a|b*)*c`))), s.replace(new RegExp(`(a|b*)*c`, "g"), "<>"), JSON.stringify(s.split(new RegExp(`(a|b*)*c`)))].join(" || ");
}

function lit4(s: string): string {
  return [s.replace(/((?:a*|b))+/, "<>"), JSON.stringify(s.match(/((?:a*|b))+/)), s.replace(/((?:a*|b))+/g, "<>"), JSON.stringify(s.split(/((?:a*|b))+/))].join(" || ");
}

function tpl4(s: string): string {
  return [s.replace(new RegExp(`((?:a*|b))+`), "<>"), JSON.stringify(s.match(new RegExp(`((?:a*|b))+`))), s.replace(new RegExp(`((?:a*|b))+`, "g"), "<>"), JSON.stringify(s.split(new RegExp(`((?:a*|b))+`)))].join(" || ");
}

function lit5(s: string): string {
  return [s.replace(/(a?){0,2}/, "<>"), JSON.stringify(s.match(/(a?){0,2}/)), s.replace(/(a?){0,2}/g, "<>"), JSON.stringify(s.split(/(a?){0,2}/))].join(" || ");
}

function tpl5(s: string): string {
  return [s.replace(new RegExp(`(a?){0,2}`), "<>"), JSON.stringify(s.match(new RegExp(`(a?){0,2}`))), s.replace(new RegExp(`(a?){0,2}`, "g"), "<>"), JSON.stringify(s.split(new RegExp(`(a?){0,2}`)))].join(" || ");
}

function lit6(s: string): string {
  return [s.replace(/(a*?)+/, "<>"), JSON.stringify(s.match(/(a*?)+/)), s.replace(/(a*?)+/g, "<>"), JSON.stringify(s.split(/(a*?)+/))].join(" || ");
}

function tpl6(s: string): string {
  return [s.replace(new RegExp(`(a*?)+`), "<>"), JSON.stringify(s.match(new RegExp(`(a*?)+`))), s.replace(new RegExp(`(a*?)+`, "g"), "<>"), JSON.stringify(s.split(new RegExp(`(a*?)+`)))].join(" || ");
}

function lit7(s: string): string {
  return [s.replace(/(?:a*|b)+/, "<>"), JSON.stringify(s.match(/(?:a*|b)+/)), s.replace(/(?:a*|b)+/g, "<>"), JSON.stringify(s.split(/(?:a*|b)+/))].join(" || ");
}

function tpl7(s: string): string {
  return [s.replace(new RegExp(`(?:a*|b)+`), "<>"), JSON.stringify(s.match(new RegExp(`(?:a*|b)+`))), s.replace(new RegExp(`(?:a*|b)+`, "g"), "<>"), JSON.stringify(s.split(new RegExp(`(?:a*|b)+`)))].join(" || ");
}

function lit8(s: string): string {
  return [s.replace(/(?:a*|b)*/, "<>"), JSON.stringify(s.match(/(?:a*|b)*/)), s.replace(/(?:a*|b)*/g, "<>"), JSON.stringify(s.split(/(?:a*|b)*/))].join(" || ");
}

function tpl8(s: string): string {
  return [s.replace(new RegExp(`(?:a*|b)*`), "<>"), JSON.stringify(s.match(new RegExp(`(?:a*|b)*`))), s.replace(new RegExp(`(?:a*|b)*`, "g"), "<>"), JSON.stringify(s.split(new RegExp(`(?:a*|b)*`)))].join(" || ");
}

function lit9(s: string): string {
  return [s.replace(/(?:a*|b){2,3}/, "<>"), JSON.stringify(s.match(/(?:a*|b){2,3}/)), s.replace(/(?:a*|b){2,3}/g, "<>"), JSON.stringify(s.split(/(?:a*|b){2,3}/))].join(" || ");
}

function tpl9(s: string): string {
  return [s.replace(new RegExp(`(?:a*|b){2,3}`), "<>"), JSON.stringify(s.match(new RegExp(`(?:a*|b){2,3}`))), s.replace(new RegExp(`(?:a*|b){2,3}`, "g"), "<>"), JSON.stringify(s.split(new RegExp(`(?:a*|b){2,3}`)))].join(" || ");
}

function lit10(s: string): string {
  return [s.replace(/(?:\s*|,)+/, "<>"), JSON.stringify(s.match(/(?:\s*|,)+/)), s.replace(/(?:\s*|,)+/g, "<>"), JSON.stringify(s.split(/(?:\s*|,)+/))].join(" || ");
}

function tpl10(s: string): string {
  return [s.replace(new RegExp(`(?:\\s*|,)+`), "<>"), JSON.stringify(s.match(new RegExp(`(?:\\s*|,)+`))), s.replace(new RegExp(`(?:\\s*|,)+`, "g"), "<>"), JSON.stringify(s.split(new RegExp(`(?:\\s*|,)+`)))].join(" || ");
}

function lit11(s: string): string {
  return [s.replace(/(?:^|,)*x/, "<>"), JSON.stringify(s.match(/(?:^|,)*x/)), s.replace(/(?:^|,)*x/g, "<>"), JSON.stringify(s.split(/(?:^|,)*x/))].join(" || ");
}

function tpl11(s: string): string {
  return [s.replace(new RegExp(`(?:^|,)*x`), "<>"), JSON.stringify(s.match(new RegExp(`(?:^|,)*x`))), s.replace(new RegExp(`(?:^|,)*x`, "g"), "<>"), JSON.stringify(s.split(new RegExp(`(?:^|,)*x`)))].join(" || ");
}

function lit12(s: string): string {
  return [s.replace(/(?:a??)*/, "<>"), JSON.stringify(s.match(/(?:a??)*/)), s.replace(/(?:a??)*/g, "<>"), JSON.stringify(s.split(/(?:a??)*/))].join(" || ");
}

function tpl12(s: string): string {
  return [s.replace(new RegExp(`(?:a??)*`), "<>"), JSON.stringify(s.match(new RegExp(`(?:a??)*`))), s.replace(new RegExp(`(?:a??)*`, "g"), "<>"), JSON.stringify(s.split(new RegExp(`(?:a??)*`)))].join(" || ");
}

function lit13(s: string): string {
  return [s.replace(/(?:(?:a*|b))*/, "<>"), JSON.stringify(s.match(/(?:(?:a*|b))*/)), s.replace(/(?:(?:a*|b))*/g, "<>"), JSON.stringify(s.split(/(?:(?:a*|b))*/))].join(" || ");
}

function tpl13(s: string): string {
  return [s.replace(new RegExp(`(?:(?:a*|b))*`), "<>"), JSON.stringify(s.match(new RegExp(`(?:(?:a*|b))*`))), s.replace(new RegExp(`(?:(?:a*|b))*`, "g"), "<>"), JSON.stringify(s.split(new RegExp(`(?:(?:a*|b))*`)))].join(" || ");
}

function lit14(s: string): string {
  return [s.replace(/(?:(?=a)|b)+/, "<>"), JSON.stringify(s.match(/(?:(?=a)|b)+/)), s.replace(/(?:(?=a)|b)+/g, "<>"), JSON.stringify(s.split(/(?:(?=a)|b)+/))].join(" || ");
}

function tpl14(s: string): string {
  return [s.replace(new RegExp(`(?:(?=a)|b)+`), "<>"), JSON.stringify(s.match(new RegExp(`(?:(?=a)|b)+`))), s.replace(new RegExp(`(?:(?=a)|b)+`, "g"), "<>"), JSON.stringify(s.split(new RegExp(`(?:(?=a)|b)+`)))].join(" || ");
}

function lit15(s: string): string {
  return [s.replace(/(?:(a)|b)+/, "<>"), JSON.stringify(s.match(/(?:(a)|b)+/)), s.replace(/(?:(a)|b)+/g, "<>"), JSON.stringify(s.split(/(?:(a)|b)+/))].join(" || ");
}

function tpl15(s: string): string {
  return [s.replace(new RegExp(`(?:(a)|b)+`), "<>"), JSON.stringify(s.match(new RegExp(`(?:(a)|b)+`))), s.replace(new RegExp(`(?:(a)|b)+`, "g"), "<>"), JSON.stringify(s.split(new RegExp(`(?:(a)|b)+`)))].join(" || ");
}

function lit16(s: string): string {
  return [s.replace(/(?:x(a)?)+/, "<>"), JSON.stringify(s.match(/(?:x(a)?)+/)), s.replace(/(?:x(a)?)+/g, "<>"), JSON.stringify(s.split(/(?:x(a)?)+/))].join(" || ");
}

function tpl16(s: string): string {
  return [s.replace(new RegExp(`(?:x(a)?)+`), "<>"), JSON.stringify(s.match(new RegExp(`(?:x(a)?)+`))), s.replace(new RegExp(`(?:x(a)?)+`, "g"), "<>"), JSON.stringify(s.split(new RegExp(`(?:x(a)?)+`)))].join(" || ");
}

function lit17(s: string): string {
  return [s.replace(/((a)|b)*/, "<>"), JSON.stringify(s.match(/((a)|b)*/)), s.replace(/((a)|b)*/g, "<>"), JSON.stringify(s.split(/((a)|b)*/))].join(" || ");
}

function tpl17(s: string): string {
  return [s.replace(new RegExp(`((a)|b)*`), "<>"), JSON.stringify(s.match(new RegExp(`((a)|b)*`))), s.replace(new RegExp(`((a)|b)*`, "g"), "<>"), JSON.stringify(s.split(new RegExp(`((a)|b)*`)))].join(" || ");
}

function lit18(s: string): string {
  return [s.replace(/((a)b){2}/, "<>"), JSON.stringify(s.match(/((a)b){2}/)), s.replace(/((a)b){2}/g, "<>"), JSON.stringify(s.split(/((a)b){2}/))].join(" || ");
}

function tpl18(s: string): string {
  return [s.replace(new RegExp(`((a)b){2}`), "<>"), JSON.stringify(s.match(new RegExp(`((a)b){2}`))), s.replace(new RegExp(`((a)b){2}`, "g"), "<>"), JSON.stringify(s.split(new RegExp(`((a)b){2}`)))].join(" || ");
}

function lit19(s: string): string {
  return [s.replace(/(?:(a)b){1,}/, "<>"), JSON.stringify(s.match(/(?:(a)b){1,}/)), s.replace(/(?:(a)b){1,}/g, "<>"), JSON.stringify(s.split(/(?:(a)b){1,}/))].join(" || ");
}

function tpl19(s: string): string {
  return [s.replace(new RegExp(`(?:(a)b){1,}`), "<>"), JSON.stringify(s.match(new RegExp(`(?:(a)b){1,}`))), s.replace(new RegExp(`(?:(a)b){1,}`, "g"), "<>"), JSON.stringify(s.split(new RegExp(`(?:(a)b){1,}`)))].join(" || ");
}

export function probe(): string {
  const out: string[] = [];
  for (const s of ['', 'a', 'aa', 'b', 'ab', 'aab', 'abc', 'xa', 'x', ',a', 'ab.cd', 'a.b.c', ' # x\n\n y', '\n', 'abcd', 'bc']) {
    out.push("0 " + JSON.stringify(s) + " " + lit0(s));
    out.push("0t " + JSON.stringify(s) + " " + tpl0(s));
    out.push("1 " + JSON.stringify(s) + " " + lit1(s));
    out.push("1t " + JSON.stringify(s) + " " + tpl1(s));
    out.push("2 " + JSON.stringify(s) + " " + lit2(s));
    out.push("2t " + JSON.stringify(s) + " " + tpl2(s));
    out.push("3 " + JSON.stringify(s) + " " + lit3(s));
    out.push("3t " + JSON.stringify(s) + " " + tpl3(s));
    out.push("4 " + JSON.stringify(s) + " " + lit4(s));
    out.push("4t " + JSON.stringify(s) + " " + tpl4(s));
    out.push("5 " + JSON.stringify(s) + " " + lit5(s));
    out.push("5t " + JSON.stringify(s) + " " + tpl5(s));
    out.push("6 " + JSON.stringify(s) + " " + lit6(s));
    out.push("6t " + JSON.stringify(s) + " " + tpl6(s));
    out.push("7 " + JSON.stringify(s) + " " + lit7(s));
    out.push("7t " + JSON.stringify(s) + " " + tpl7(s));
    out.push("8 " + JSON.stringify(s) + " " + lit8(s));
    out.push("8t " + JSON.stringify(s) + " " + tpl8(s));
    out.push("9 " + JSON.stringify(s) + " " + lit9(s));
    out.push("9t " + JSON.stringify(s) + " " + tpl9(s));
    out.push("10 " + JSON.stringify(s) + " " + lit10(s));
    out.push("10t " + JSON.stringify(s) + " " + tpl10(s));
    out.push("11 " + JSON.stringify(s) + " " + lit11(s));
    out.push("11t " + JSON.stringify(s) + " " + tpl11(s));
    out.push("12 " + JSON.stringify(s) + " " + lit12(s));
    out.push("12t " + JSON.stringify(s) + " " + tpl12(s));
    out.push("13 " + JSON.stringify(s) + " " + lit13(s));
    out.push("13t " + JSON.stringify(s) + " " + tpl13(s));
    out.push("14 " + JSON.stringify(s) + " " + lit14(s));
    out.push("14t " + JSON.stringify(s) + " " + tpl14(s));
    out.push("15 " + JSON.stringify(s) + " " + lit15(s));
    out.push("15t " + JSON.stringify(s) + " " + tpl15(s));
    out.push("16 " + JSON.stringify(s) + " " + lit16(s));
    out.push("16t " + JSON.stringify(s) + " " + tpl16(s));
    out.push("17 " + JSON.stringify(s) + " " + lit17(s));
    out.push("17t " + JSON.stringify(s) + " " + tpl17(s));
    out.push("18 " + JSON.stringify(s) + " " + lit18(s));
    out.push("18t " + JSON.stringify(s) + " " + tpl18(s));
    out.push("19 " + JSON.stringify(s) + " " + lit19(s));
    out.push("19t " + JSON.stringify(s) + " " + tpl19(s));
  }
  return out.join("\n");
}
