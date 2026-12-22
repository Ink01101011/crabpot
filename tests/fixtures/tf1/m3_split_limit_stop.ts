// J105-TF1X (m3): split with a limit, a non-empty ASCII separator, stopping early; the edges.
export function probe(): string {
  const s: string = JSON.parse('"a,b,,c,\u00e9,\ud83d\ude00,"');
  const out: string[] = [];
  for (const n of [1, 2, 3, 4, 6, 7, 8, 100, 4294967295, -1, 2.9]) {
    out.push(JSON.stringify(s.split(",", n)));
  }
  out.push(JSON.stringify("a::b::".split("::", 2)), JSON.stringify(",,".split(",", 5)), JSON.stringify("".split(",", 3)), JSON.stringify("abc".split(",", 1)));
  return out.join(" ");
}
