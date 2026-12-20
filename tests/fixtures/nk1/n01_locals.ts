// Locals that JS keeps apart and Python's NFKC folds: ligature, fullwidth, math bold, superscript, long s, Kelvin, a combining accent.
export function probe(): string {
  const ﬁx = 1;
  const fix = 2;
  const ｘ = 3;
  const x = 4;
  const 𝐲 = 5;
  const y = 6;
  const zⁱ = 7;
  const zi = 8;
  const ſt = 9;
  const st = 10;
  const K = 11;
  const K = 12;
  const é = 13;
  const é = 14;
  return JSON.stringify([ﬁx, fix, ｘ, x, 𝐲, y, zⁱ, zi, ſt, st, K, K, é, é]);
}
