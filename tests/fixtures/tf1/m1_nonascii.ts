// J105-TF1X (M1): includes / startsWith / endsWith on non-ASCII and astral text, by UTF-16 unit.
export function probe(): string {
  const s: string = JSON.parse('"a\u00e9b\ud83d\ude00c\u0e01\u0e32d"');
  const hi: string = JSON.parse('"\ud83d"');
  const lo: string = JSON.parse('"\ude00"');
  const out: any[] = [
    s.includes("b"), s.includes("c"), s.includes("bc"), s.includes("\u00e9b"), s.includes(hi), s.includes(lo),
    s.includes(hi + lo + "c"), s.includes("\u0e32d"), s.includes("x"), s.includes(""),
    s.startsWith("a"), s.startsWith("a\u00e9"), s.startsWith("ab"), s.startsWith(""), hi.startsWith(hi),
    s.endsWith("d"), s.endsWith("\u0e32d"), s.endsWith(lo + "c\u0e01\u0e32d"), s.endsWith("cd"), s.endsWith(""),
    "\ud83d\ude00".startsWith(hi), "\ud83d\ude00".endsWith(lo), "x\ud83d\ude00".includes(lo),
    s.includes("c", 4), s.includes("c", 6), s.includes(lo, 3), s.startsWith("b", 2), s.startsWith(lo, 4), s.endsWith(hi, 4),
  ];
  return out.join(",");
}
