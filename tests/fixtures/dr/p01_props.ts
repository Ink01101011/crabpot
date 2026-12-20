function re(p: string, f: string): RegExp {
  return new RegExp(p, f);
}

function sources(): string[] {
  return [
    re("a/b", "").source,
    re("[/]", "").source,
    re("\\/", "").source,
    re("\n", "").source,
    re("\r\u2028\u2029", "").source,
    re("", "").source,
    re("\\\n", "").source,
    re("[\\/]/", "").source,
  ];
}

function strings(): string[] {
  const x = new RegExp("x", "y");
  return [String(new RegExp("a/b", "gu")), `${x}`, new RegExp("a", "").toString(), String(new RegExp("", "g"))];
}

function booleans(r: RegExp): boolean[] {
  return [r.global, r.ignoreCase, r.multiline, r.dotAll, r.unicode, r.unicodeSets, r.sticky, r.hasIndices];
}

function flagsAndBooleans(): unknown {
  const all = new RegExp("a", "yigsmd");
  const none = new RegExp("a");
  return [all.flags, booleans(all), none.flags, booleans(none)];
}

function lastIndexSequence(): unknown {
  const out: unknown[] = [];
  const r = new RegExp("a", "g");
  r.lastIndex = 5;
  out.push("aaa".replace(r, "b"), r.lastIndex);
  r.lastIndex = 2;
  out.push("aaa".match(r), r.lastIndex);
  r.lastIndex = 1;
  out.push(r.test("xa"), r.lastIndex);
  const s = new RegExp("a");
  s.lastIndex = 3;
  out.push(s.test("a"), s.lastIndex);
  const t = new RegExp("a", "g");
  t.lastIndex = 1.7;
  const first = t.exec("aaa");
  out.push(first === null ? null : first.index, t.lastIndex);
  t.lastIndex = -1;
  const second = t.exec("aaa");
  out.push(second === null ? null : second.index, t.lastIndex);
  return out;
}

function arithmeticLastIndex(): unknown {
  const r = new RegExp("a", "g");
  r.lastIndex = 1;
  r.lastIndex += 1;
  const at = r.lastIndex;
  r.lastIndex++;
  return [at, r.lastIndex, r.exec("aaaa") === null];
}

function valueKind(): unknown {
  const r = new RegExp("a", "g");
  const same = r;
  return [typeof r, JSON.stringify(r), JSON.stringify({ r }), JSON.stringify([r], null, 1), r === r, r === same, r === new RegExp("a", "g"), r ? 1 : 0, r.foo];
}

function copies(): unknown {
  const r = new RegExp("x", "g");
  return [new RegExp(r).source, new RegExp(r).flags, new RegExp(r, "i").flags, new RegExp(r, "i").source];
}

function coerced(): unknown {
  const none = null as unknown as string;
  const num = 12 as unknown as string;
  let message = "";
  try {
    new RegExp("x", none as unknown as string);
  } catch (error) {
    message = (error as Error).message;
  }
  return [new RegExp(none).source, new RegExp(num).source, message];
}

function searched(): unknown {
  const g = new RegExp("b", "g");
  g.lastIndex = 2;
  const y = new RegExp("b", "y");
  y.lastIndex = 1;
  return ["abc".search(g), g.lastIndex, "abc".search(y), y.lastIndex, "abc".search(/c/), "abc".search(re("z", "")), "a.c".search(".")];
}

export function probe(): string {
  return JSON.stringify([sources(), strings(), flagsAndBooleans(), lastIndexSequence(), arithmeticLastIndex(), valueKind(), copies(), coerced(), searched()]);
}
