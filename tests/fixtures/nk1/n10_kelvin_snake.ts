// Kelvin K and fullwidth capitals next to ASCII camelCase: Python sees the NFKC form after snake_case.
export function probe(): string {
  const aK = 1;
  const a_k = 2;
  const ｆｏｏＢａｒ = 3;
  const fooBar = 4;
  const ｌｅｎ = 5;
  return JSON.stringify([aK, a_k, ｆｏｏＢａｒ, fooBar, ｌｅｎ, [1, 2].length]);
}
