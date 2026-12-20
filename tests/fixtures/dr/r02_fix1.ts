function t(f: () => unknown): unknown {
  try {
    return f();
  } catch (e) {
    return "E:" + (e as Error).name + ":" + (e as Error).message;
  }
}

function two(m: string, a: string, b: string, c: string): string {
  return [m, String(a), String(b), String(c)].join(",");
}
function dflt(m: string, d: number = 5, e: string = "x"): string {
  return m + d + e;
}
function rst(m: string, ...r: unknown[]): string {
  return m + r.length;
}
function none(): string {
  return "n";
}

function arity(): unknown[] {
  const out: unknown[] = [];
  out.push("xay".replace(/a/, two), "xay".replace("a", two), "xay".replaceAll("a", two));
  out.push("xay".replace(/a/, dflt), "xay".replace(/(a)/, dflt), "xay".replace(/a/, rst), "xay".replace(/a/, none));
  out.push(["p", "q"].map(two), ["p", "q"].map(dflt));
  out.push(two("m", "a", "b", "c"), none(), dflt("z"));
  return out;
}

class Box {
  n: number;
  constructor(n: number) {
    this.n = n;
  }
  valueOf(): number {
    return this.n;
  }
}
class Named {
  toString(): string {
    return "NAMED";
  }
}

function prims(): unknown[] {
  const out: unknown[] = [];
  const o = { n: 1, toString: () => "OBJ" };
  out.push(String(o), `${o}`, "" + o, [o].join(), o + "!", "!" + o);
  out.push("abc".replace("b", () => o as unknown as string), "abc".replace("b", o as unknown as string));
  out.push("abc".replace(/b/, () => o as unknown as string), "abc".replace(/b/, o as unknown as string));
  const v = { valueOf: () => 5 };
  out.push(String(v), `${v}`, "" + v, v + 1, (v as unknown as number) * 2, [v].join(), (v as unknown as number) < 6);
  const both = { valueOf: () => 7, toString: () => "S" };
  out.push(String(both), `${both}`, "" + both, both + "", (both as unknown as number) + 1, [both].join());
  const objs = { valueOf: () => ({}), toString: () => "T" };
  out.push(String(objs), "" + objs, t(() => String({ toString: () => ({}), valueOf: () => ({}) })));
  const viaValue = { toString: () => ({}) as unknown as string, valueOf: () => 9 };
  out.push(t(() => String(viaValue)), t(() => "" + viaValue));
  const plain = { a: 1 };
  out.push(String(plain), `${plain}`, "" + plain, [plain].join(), plain + "|", "abc".replace("b", plain as unknown as string));
  out.push(String(new Box(4)), "" + new Box(4), (new Box(4) as unknown as number) + 1, `${new Named()}`, "" + new Named());
  out.push(1 + ([2] as unknown as number), [1] + [2], ({} as unknown as number) + 1);
  const data = { toString: 5, valueOf: "x" };
  out.push(t(() => String(data)), t(() => "" + data));
  return out;
}

function groupsOf(): unknown[] {
  const out: unknown[] = [];
  const m = /(?<year>\d{4})-(?<mo>\d{2})/.exec("on 2026-12")!;
  const g = m.groups!;
  out.push(t(() => String(g)), t(() => `${g}`), t(() => "" + g), t(() => [g].join()), t(() => g + 1));
  out.push(g.year, g.mo, Object.keys(g), Object.entries(g), JSON.stringify(g), typeof g, { ...g });
  out.push("x".replace(/(?<a>x)/, (...a) => String(typeof a[a.length - 1])));
  out.push(t(() => "x".replace(/(?<a>x)/, (...a) => String(a[a.length - 1]))));
  out.push(t(() => "x".replace(/(?<a>x)/, (m0, p1, off, str, gr) => (gr as { a: string }).a)));
  const { year } = g as { year: string };
  out.push(year, "year" in g, Object.prototype.hasOwnProperty.call(g, "mo"));
  out.push(t(() => String("2026-12".match(/(?<y>\d+)/d)!.indices!.groups)));
  return out;
}

function stored(): unknown[] {
  const out: unknown[] = [];
  const s = "a1b22c333";
  const r = new RegExp("\\d+", "g");
  const it = s.matchAll(r);
  r.lastIndex = 5;
  const first = it.next();
  out.push(first.done, (first.value as RegExpMatchArray)[0], r.lastIndex);
  out.push([...it].map((m) => m[0]), it.next().done, it.next().value, [...it].length);
  const it2 = s.matchAll(r);
  r.lastIndex = 0;
  const names: string[] = [];
  for (const m of it2) {
    names.push(m[0]);
    if (m[0] === "22") break;
  }
  out.push(names, [...it2].map((m) => m[0]), r.lastIndex);
  out.push(Array.from(s.matchAll(r)).length, Array.from(s.matchAll(r), (m) => m.index), r.lastIndex);
  const it3 = s.matchAll(/\d/g);
  out.push(Array.from(it3).length, Array.from(it3).length, it3.next().done);
  const it4 = s.matchAll(new RegExp("", "gu"));
  let n = 0;
  while (!it4.next().done) n++;
  out.push(n);
  out.push(t(() => s.matchAll(/\d/)), t(() => Array.from("x".matchAll(new RegExp("x", "")))));
  return out;
}

function strings(): unknown[] {
  const out: unknown[] = [];
  const arg = (v: unknown): string => v as string;
  out.push([..."a.b.a".matchAll(arg("a"))].map((m) => m.index), [..."a.b.a".matchAll(arg("."))].length);
  out.push([..."ab".matchAll(arg(""))].length, [..."aundefined".matchAll(arg(undefined))].length);
  out.push([..."a1b1".matchAll(arg(1))].map((m) => m.index), [..."xnullx".matchAll(arg(null))].map((m) => m.index));
  out.push(t(() => [..."a".matchAll(arg("("))]), t(() => [..."A".matchAll(arg("a"))].length));
  for (const m of "😀a😀".matchAll(arg("."))) out.push(m[0].length);
  return out;
}

export function probe(): string {
  return JSON.stringify([arity(), prims(), groupsOf(), stored(), strings()], (k, v) => (v === undefined ? "U" : v));
}
