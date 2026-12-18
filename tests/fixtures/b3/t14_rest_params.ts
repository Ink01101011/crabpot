function canDo(by: string, ...caps: string[]): boolean {
  if (by === "human") return true;
  return caps.some((c) => c === by);
}

function requireCap(by: string, ...caps: string[]): string {
  if (!canDo(by, ...caps)) return `"${by}" lacks ${caps.map((c) => `"${c}"`).join(" or ")}`;
  return `ok ${caps.length}`;
}

function count(...xs: number[]): number {
  return xs.length;
}

export function probe(): string {
  const more = ["c", "d"];
  return JSON.stringify([
    canDo("human"),
    canDo("a", "a", "b"),
    canDo("z", "a"),
    requireCap("x", "a", "b"),
    requireCap("a", "a"),
    count(),
    count(1, 2, 3),
    count(...[4, 5], 6),
    requireCap("c", ...more),
  ]);
}
