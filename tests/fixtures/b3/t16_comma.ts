function key(q: unknown, req?: 1): unknown {
  return req && q === "human"
    ? 1
    : (req && (q = (q as { capability?: unknown } | null | undefined)?.capability), typeof q === "string" && q);
}

export function probe(): string {
  let n = 0;
  const v = (n++, n++, n);
  const k = (x: unknown, req?: 1): unknown =>
    req && x === "human" ? 1 : (req && (x = (x as { capability?: unknown } | null)?.capability), typeof x === "string" && x);
  return JSON.stringify([
    key("human", 1),
    key({ capability: "review" }, 1),
    key({ capability: 3 }, 1),
    key("plain"),
    key(null, 1),
    v,
    n,
    k("human", 1),
    k({ capability: "c" }, 1),
    k("s"),
  ]);
}
