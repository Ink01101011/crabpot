interface Data {
  tags: string[];
  meta: { n: number; missing?: undefined };
  shared?: number[];
  again?: number[];
  self?: Data;
}

function cloneData(data: Data, mode: string): Data {
  if (mode === "deep") {
    if (typeof globalThis.structuredClone !== "function") {
      throw new Error("unavailable");
    }
    return globalThis.structuredClone(data) as Data;
  }
  return { ...data };
}

export function probe(): string {
  const shared = [1, 2];
  const d: Data = { tags: ["a"], meta: { n: -0, missing: undefined }, shared, again: shared };
  d.self = d;
  const c = cloneData(d, "deep");
  const s = cloneData(d, "shallow");
  const m = new Map<string, number[]>([["k", shared]]);
  const mc = structuredClone(m);
  const out: unknown[] = [
    c === d,
    c.self === c,
    c.shared === c.again,
    c.shared === shared,
    c.tags === d.tags,
    Object.is(c.meta.n, -0),
    "missing" in c.meta,
    s.tags === d.tags,
    JSON.stringify(c.tags),
    mc.get("k") === shared,
    JSON.stringify([...mc]),
  ];
  const sc = structuredClone(new Set<number[]>([shared]));
  out.push([...sc][0] === shared, JSON.stringify([...sc]));
  return JSON.stringify(out);
}
