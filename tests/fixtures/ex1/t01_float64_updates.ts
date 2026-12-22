// J105-EX1: a Float64Array element updated, compound-assigned and assigned as a value: read once,
// ToNumeric, the converted double stored at a valid index only; the value is JS's.
export function probe(): string {
  const ta = new Float64Array(3);
  ta[0] = 1.5;
  ta[1]++;
  ++ta[1];
  const a = ta[0]++;
  const b = --ta[0];
  ta[2] += 0.25;
  ta[2] *= 4;
  const c = (ta[2] -= "0.5" as any);
  const d = ta[5]++;
  const e = (ta[1] = "7" as any);
  let i = 0;
  ta[i++] += 10;
  const f = (ta[3] ??= 9);
  ta[0] ||= 100;
  return [a, b, c, d, String(e) + typeof e, i, f, [ta[0], ta[1], ta[2]].join("/"), ta.length].join(",");
}
