// J105-RXX (m3 of J105-RXR): the fast path's shortcut cases rx01_loops.ts lacks, from J105-RXR's
// probes/rxr_probes.ts verbatim: `match` with g on a non-ASCII or astral subject, a regex without g
// with lastIndex preset (test / exec / replace leave it alone), a gu loop whose match ends before a
// lone trail surrogate, and an astral or lone-surrogate literal replacement.
const results: string[] = [];

function show(v: unknown): string {
  return JSON.stringify(v, (_k, x) => (x === undefined ? "<U>" : x));
}

function P(name: string, f: () => unknown): void {
  let v: unknown;
  try {
    v = f();
  } catch (e) {
    v = "throw " + (e as Error).constructor.name;
  }
  results.push(name + "\t" + show(v));
}

function arr(m: RegExpExecArray | RegExpMatchArray | null): unknown {
  if (m === null) return null;
  const a: unknown[] = [];
  for (let i = 0; i < m.length; i++) a.push(m[i]);
  return [a, m.index, m.groups === undefined ? "<nog>" : Object.entries(m.groups)];
}

function idx(it: IterableIterator<RegExpMatchArray>): number[] {
  const out: number[] = [];
  for (const m of it) out.push(m.index as number);
  return out;
}

export function probe(): string {
P("match-g-nonascii", () => "é1é22ü".match(/\d+/g));
P("match-g-nonascii-empty", () => "éé".match(/x*/g));
P("match-g-astral-nou", () => "😀a😀".match(/[^a]/g)!.map((s) => s.length));
P("match-g-astral-u", () => "a😀bb😀".match(/[a-z]+/gu));
P("match-g-lone-u", () => "a\ud83db\ude00c".match(/[a-z]/gu));
P("match-g-lastidx-reset", () => {
  const r = /b/g;
  r.lastIndex = 7;
  const m = "abcb".match(r);
  return [m, r.lastIndex];
});
P("exec-g-lastidx-in-pair-u", () => {
  const r = /x/gu;
  r.lastIndex = 2;
  const m = r.exec("a😀x");
  return [arr(m), r.lastIndex];
});
P("matchAll-empty-u", () => idx("😀😀".matchAll(/(?:)/gu)));
P("test-nog-lastidx-kept", () => {
  const r = /b/;
  r.lastIndex = 3;
  const a = r.test("abcb");
  const m = r.exec("xxb");
  const s = "abab".replace(r, "-");
  return [a, arr(m), s, r.lastIndex];
});
P("test-nog-u-astral", () => {
  const r = /b/u;
  r.lastIndex = 2;
  return [r.test("😀b"), arr(r.exec("😀b")), r.lastIndex];
});
P("replace-nog-quick-lastidx", () => {
  const r = /a/;
  r.lastIndex = 5;
  return ["banana".replace(r, "o"), r.lastIndex];
});
P("replace-nomatch-template", () => "abc".replace(/z/, "$<n>$1$&"));
P("replace-g-literal-nonascii", () => "héllo wörld".replace(/o/g, "0"));
P("replace-g-literal-astral-repl", () => "a.b.c".replace(/\./g, "😀"));
P("replace-g-lone-surrogate-join", () => {
  const s = "x\ud83dx".replace(/x$/g, "\ude00");
  return [s.length, s.codePointAt(1)];
});
// J105-RXX: a whole astral character in a `findall` match without `u` (its two units rejoined)
P("match-g-astral-run-nou", () => "\ud83d\ude00a\ud83d\ude00\ud83d\ude00".match(/[^a]+/g));
P("match-g-astral-run-cp", () => "x\ud83d\ude00y\ud83d\ude00".match(/[^xy]+/g)!.map((s) => [s.length, s.codePointAt(0)]));

return results.join("\n");
}
