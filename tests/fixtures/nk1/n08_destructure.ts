// Destructured parameters and bindings whose keys or names fold.
function opts({ ﬁx, fix }: { ﬁx: number; fix: number }): number {
  return ﬁx * 10 + fix;
}
export function probe(): string {
  const { ｘ, x } = { ｘ: 1, x: 2 };
  const [ſ, s] = [3, 4];
  return JSON.stringify([opts({ ﬁx: 5, fix: 6 }), ｘ, x, ſ, s]);
}
