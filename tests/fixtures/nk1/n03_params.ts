// Parameters that NFKC folds into each other, and a parameter that folds into a local.
function pair(ｘ: number, x: number): number {
  return ｘ * 10 + x;
}
function shadow(K: number): number {
  const K = 5;
  return K * 10 + K;
}
const arrow = (𝐚: string, a: string): string => 𝐚 + a;
export function probe(): string {
  return JSON.stringify([pair(1, 2), shadow(3), arrow("p", "q")]);
}
