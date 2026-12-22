// J105-CF1: neighbours: a switch with fall-through inside a for-in, a labelled for-in left from a
// nested for-of, and a case test holding an arrow function (evaluated only when reached).
export function probe(): string {
  const o: Record<string, number> = { a: 1, b: 2, c: 3, d: 4 };
  const out: string[] = [];
  outer: for (const k in o) {
    switch (o[k] % 3) {
      case 1:
        out.push("one-" + k);
      case 2:
        if (k === "b") continue outer;
        out.push("two-" + k);
        break;
      default:
        for (const ch of "xyz") {
          if (ch === "y") continue outer;
          out.push(k + ch);
        }
    }
    out.push("end-" + k);
  }
  let calls = 0;
  const pick = (n: number): string => {
    switch (n) {
      case [1, 2].map((v) => v * 10).reduce((a, b) => a + b, 0):
        calls += 1;
      case 5:
        return "five-or-thirty";
      default:
        return "other";
    }
  };
  out.push(pick(30), pick(5), pick(7), String(calls));
  return JSON.stringify(out);
}
