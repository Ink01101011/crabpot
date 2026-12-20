// A catch binding, a for-of variable and a nested function that NFKC folds into a neighbour.
export function probe(): string {
  const e = "outer";
  let seen = "";
  try {
    throw new Error("boom");
  } catch (ｅ) {
    seen = (ｅ as Error).message + "/" + e;
  }
  const v = 10;
  let sum = 0;
  for (const 𝐯 of [1, 2]) {
    sum += 𝐯 * v;
  }
  const ｓtep = (): string => "nested";
  const step = "value";
  return JSON.stringify([seen, sum, ｓtep(), step]);
}
