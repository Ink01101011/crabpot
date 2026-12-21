class K {
  toString(radix: number): string {
    return "K" + radix;
  }
}
function go(x: K | number): string {
  return x.toString(16);
}
export function probe(): string {
  return go(new K()) + "|" + go(255) + "|" + new K().toString(16);
}
