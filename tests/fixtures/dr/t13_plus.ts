// DR-T13: `+` of every primitive and object kind against every other, as Node answers it: a boolean,
// null and undefined go through ToNumber, a string-valued valueOf makes a concatenation, a BigInt
// does not mix.
class SV { valueOf(): string { return "s"; } }
class NV { valueOf(): number { return 5; } }
class OB { valueOf(): object { return {}; } toString(): string { return "ts"; } }
class BI { valueOf(): bigint { return 3n; } }
class UN { valueOf(): undefined { return undefined; } }
function t(f: () => unknown): unknown {
  try { return f(); } catch (e) { return "E:" + (e as Error).name + ":" + (e as Error).message; }
}
const vals: unknown[] = [1, 1.5, -0, NaN, Infinity, "a", "", true, false, null, undefined, 10n, [], [1], [1, 2], {}, new SV(), new NV(), new OB(), new BI(), new UN(), { valueOf: () => "q" }, { valueOf: () => 7 }, { toString: () => "x" }];
export function probe(): string {
  const out: unknown[] = [];
  for (const a of vals) {
    const row: unknown[] = [];
    for (const b of vals) {
      row.push(t(() => String((a as any) + (b as any))));
    }
    out.push(row);
  }
  out.push(t(() => 1 + (true as any)), t(() => (null as any) + 1), t(() => (undefined as any) + 1), t(() => (undefined as any) + (null as any)), t(() => true + (true as any)));
  let x: any = 1; x += true; out.push(x);
  let y: any = 1; y += null; out.push(y);
  return JSON.stringify(out, (k, v) => (v === undefined ? "U" : typeof v === "number" && (v !== v || v === Infinity || v === -Infinity) ? String(v) : v));
}
