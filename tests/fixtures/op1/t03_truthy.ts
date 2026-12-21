// J105-OP1: ToBoolean wherever a value is tested (if, ?:, !, while), for proven and unproven
// values, against Node.
function viaIf(v: unknown): number {
  if (v) {
    return 1;
  }
  return 0;
}

function viaNot(v: unknown): boolean {
  return !v;
}

function viaWhile(v: unknown): number {
  let n = 0;
  while (v && n < 1) {
    n += 1;
  }
  return n;
}

export function probe(): string {
  const values: unknown[] = [0, -0, NaN, "", " ", "0", "false", null, undefined, [], {}, 0n, 2n, false, true, 1, -1, 0.5, Infinity];
  const general = values.map((v) => [viaIf(v), viaNot(v), v ? "t" : "f", viaWhile(v)]);
  const s = "x".slice(1);
  const n = 0.5 * -0;
  const m = 3;
  const b = 1 > 2;
  const proven = [s ? 1 : 0, !s, n ? 1 : 0, !n, m ? 1 : 0, b ? 1 : 0, !b];
  return JSON.stringify([general, proven]);
}
