function ex(m: RegExpExecArray | null): unknown {
  if (m === null) return null;
  return [[...m], m.index, m.groups ?? null, (m as any).indices ?? null];
}

function sticky(s: string): boolean {
  return /a/y.test(s);
}

function globalState(s: string): unknown {
  const r = /a/g;
  const first = r.test(s);
  return [first, r.lastIndex];
}

function viaFunction(): unknown {
  return [sticky("a"), sticky("a"), sticky("ba")];
}

function loopState(): unknown {
  const out: unknown[] = [];
  for (let i = 0; i < 3; i++) {
    const r = /a/gu;
    out.push([r.test("aaa"), r.lastIndex]);
  }
  return out;
}

function make(): RegExp {
  return /a/g;
}

function identity(): unknown {
  const r = /a/;
  return [/a/ === /a/, /a/g === /a/g, /a/u === /a/u, make() === make(), r === r, r !== /a/, make() !== make()];
}

function lastIndexWrites(): unknown {
  const r = /a/g;
  r.lastIndex = 2;
  const first = r.exec("aaaa");
  const second = r.lastIndex;
  r.lastIndex = 9;
  const third = r.exec("aaaa");
  return [first === null ? null : first.index, second, third, r.lastIndex];
}

function stickyAt(): unknown {
  const r = /a/y;
  r.lastIndex = 1;
  const hit = r.test("ba");
  const kept = r.lastIndex;
  const miss = r.test("ba");
  return [hit, kept, miss, r.lastIndex];
}

function flagsOf(): unknown {
  const r = /a/dgimsuy;
  return [r.flags, r.source, r.global, r.sticky, r.unicode, r.hasIndices, String(r), `${/a\/b/g}`];
}

function methods(): unknown {
  const s = "a1b22c333";
  return [
    s.replace(/\d+/gu, "#"),
    s.replace(/(?<d>\d)/, "_"),
    s.match(/\d{2,}/gu),
    s.match(/(?<l>[a-c])(\d)/d)?.index,
    [...s.matchAll(/(?<l>[a-c])/gu)].map((m) => m[0] + m.index),
    s.split(/\d+/u),
    s.split(/(?<n>\d)/),
    s.search(/b/u),
    "x".search(/y/u),
    "aBc".replace(/b/i, "-"),
    "aBc".replace(/b/iu, "-"),
  ];
}

export function probe(): string {
  const out: unknown[] = [];
  out.push(/\u{1F600}/u.test("😀"), /^.$/u.test("😀"), /^.$/.test("😀"));
  out.push(/[😀]/u.test("😀"), /^[😀]$/.test("😀"), /[😀]/u.test("a😀"));
  out.push(ex(/(?<y>\d{4})/d.exec("in 2024!")));
  out.push(viaFunction(), loopState(), globalState("aaa"), identity());
  out.push(/a$/m.test("a\nb"), /^b/m.test("a\nb"), /./s.test("\n"), /./.test("\n"));
  out.push(/\B/.test(""), /\b/.test(""), /[]/.test("a"), /[^]/.test("a"));
  out.push(ex(/(?<n>a)\k<n>/.exec("xaay")), ex(/(a*)*/.exec("aab")), ex(/(a*)+/.exec("b")));
  out.push(/\u017f/i.test("s"), /\u212a/iu.test("k"), /\u212a/i.test("k"), /s/i.test("\u017f"), /s/iu.test("\u017f"));
  out.push(/\u{17f}/i.test("S"), /[\u0100-\u017f]/i.test("\u0101"), /\xe9/i.test("\xc9"), /a/m.test("a"), /a/iu.test("A"));
  // patterns Node accepts that `re` cannot compile (Annex B and friends)
  out.push(ex(/(?=a)*/.exec("a")), ex(/[a-\d]/.exec("-")), /a{99999}/.test("a"), ex(/a{,2}/.exec("a{,2}")));
  out.push(ex(/{/.exec("{")), ex(/]/.exec("]")), ex(/\B/.exec("")), ex(/a\B/.exec("ab")));
  out.push(/\p{L}/.test("p{L}"), /\p{L}/.test("é"), ex(/\1(a)/.exec("a")), ex(/(?:)/.exec("")));
  out.push(lastIndexWrites(), stickyAt(), flagsOf(), methods());
  return JSON.stringify(out);
}
