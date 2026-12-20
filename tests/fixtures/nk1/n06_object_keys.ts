// Object-literal keys that NFKC folds, read as attributes (o.key) and listed.
export function probe(): string {
  const o = { ﬁx: 1, fix: 2, ｘ: 3 };
  const p: { ſ: number; s: number } = { ſ: 4, s: 5 };
  return JSON.stringify([o.ﬁx, o.fix, o.ｘ, Object.keys(o), p.ſ, p.s, Object.keys(p)]);
}
