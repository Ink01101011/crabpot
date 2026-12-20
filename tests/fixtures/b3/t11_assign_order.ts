function g(p: number) { return p * 2; }
export function probe(): string {
  const log: string[] = [];
  const f = (s: string) => { log.push(s); return s; };
  let a = 1, b = 2, c = 3;
  const r1 = (a = b = c);
  let x = 1;
  x += (x = 5);
  let s = "a";
  const r2 = (s += "b") + s;
  let n: number | undefined;
  const r3 = [n ??= 4, n ??= 9, (n ||= 7), (n &&= 0), (n &&= 3), n];
  let t = `v${(a = 10)}-${a}`;
  let i = 0;
  const parts: number[] = [];
  let m: number | null;
  const q = [1, 2, 3];
  let idx = 0;
  while ((m = q[(idx = idx + 1) - 1] ?? null) !== null) parts.push(m);
  let k = 0;
  const flag = false && (k = 1);
  const flag2 = true || (k = 2);
  const flag3 = (null as number | null) ?? (k = 3);
  const cond = k > 0 ? (k = 8) : (k = 9);
  let u = 5;
  const sub = (u -= 2) * (u *= 3);
  const callarg = g(a = 4) + a;
  return JSON.stringify([r1, a, b, c, x, r2, s, r3, t, parts, m, flag, flag2, flag3, k, cond, sub, u, callarg, log]);
}
