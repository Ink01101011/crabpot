// J105-BIX (M1): a BigInt as a property key of an array or a string is its decimal text, so a
// non-negative one is an index (-0n is 0n); a negative one names no element.
function show(v: unknown): string {
  if (typeof v === "bigint") return String(v) + "n";
  if (typeof v === "string") return JSON.stringify(v);
  return String(v);
}
function t(f: () => unknown): string {
  try { return show(f()); } catch (e) { const x = e as Error; return x.name + ": " + x.message; }
}
export function probe(): string {
  const arr: any = [10, 20, 30];
  const s: any = "abc";
  const i: any = 2n;
  const o: any = { "1": "one" };
  const out: string[] = [];
  out.push(t(() => arr[1n]));
  out.push(t(() => arr[i]));
  out.push(t(() => arr[-0n]));
  out.push(t(() => arr[-1n]));
  out.push(t(() => arr[3n]));
  out.push(t(() => s[1n]));
  out.push(t(() => s[5n]));
  out.push(t(() => o[1n]));
  out.push(t(() => 1n in arr));
  out.push(t(() => 3n in arr));
  out.push(t(() => Object.hasOwn(arr, 0n)));
  out.push(t(() => { arr[1n] = 99; return arr.join(","); }));
  out.push(t(() => { arr[3n] = 40; return arr.join(","); }));
  return out.join("\n");
}
