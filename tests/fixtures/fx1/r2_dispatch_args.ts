class K {
  join(a: number, b: number): string {
    return "K" + a + b;
  }
  indexOf(a: number, b: number, c: number): number {
    return a + b + c;
  }
  slice(a: number, b: number, c: number): string {
    return "S" + a + b + c;
  }
  includes(a: string, b: number, c: number): boolean {
    return false;
  }
  trim(a: number): string {
    return "T" + a;
  }
}
function j(k: K | string[]): string {
  return k.join("-", 2);
}
function i(k: K | number[]): number {
  return k.indexOf(2, 0, 7);
}
function s(k: K | string): string {
  return k.slice(1, 3, 9);
}
function n(k: K | string): boolean {
  return k.includes("b", 0, 1);
}
function t(k: K | string): string {
  return k.trim(4);
}
export function probe(): string {
  const k = new K();
  return [
    j(["a", "b"]), j(k), i([1, 2, 3]), i(k), s("abcdef"), s(k), n("abc"), n(k), t("  q "), t(k),
  ].join("|");
}
function j2(k: K | string[]): string {
  return k.join(1, 2);
}
export function probeJoin(): string {
  return j2(["x", "y"]) + "|" + j2(new K());
}
