export function make(n: number): string {
  class K { v() { return n; } }
  const k: any = new K();
  return String(k.v()) + Object.keys(K).length + Object.getOwnPropertyNames(new K()).length;
}
export function probe(): string {
  let last = "";
  for (let i = 0; i < 10000; i++) last = make(i);
  return last;
}
