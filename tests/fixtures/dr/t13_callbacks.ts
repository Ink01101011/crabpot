// DR-T13: every runtime callback slot calls a declared function as JS does: a parameter the slot
// did not pass is `undefined`, an argument the function did not declare is dropped.
function many(a: unknown, b: unknown, c: unknown, d: unknown, e: unknown, f: unknown): string {
  return [a, b, c, d, e, f].map((x) => (x === undefined ? "U" : String(x))).join("|");
}
function one(a: unknown): string {
  return "1:" + String(a);
}
function none(): string {
  return "n";
}
function two(a: unknown, b: unknown, c: unknown): string {
  return "2:" + String(a) + String(b) + String(c);
}
function cmp(a: number, b: number, c: unknown, d: unknown): number {
  return a - b + (c === undefined ? 0 : 1) + (d === undefined ? 0 : 1);
}
function cmpOne(a: number): number {
  return a;
}
function red(acc: number, v: number, i: number, arr: number[], x: unknown, y: unknown): number {
  return acc + v + (x === undefined ? 0 : 100) + (y === undefined ? 0 : 1000);
}
function rep(k: string, v: unknown, a: unknown, b: unknown): unknown {
  return typeof v === "number" ? v + 1 + (a === undefined ? 0 : 100) + (b === undefined ? 0 : 1000) : v;
}
function repOne(k: string): unknown {
  return k === "skip" ? undefined : k.length;
}
function repNone(): unknown {
  return 7;
}
function dflt(k: string, v: unknown, extra: number = 5): unknown {
  return typeof v === "number" ? v + extra : v;
}
function rest(k: string, ...more: unknown[]): unknown {
  return k + more.length;
}
function t(f: () => unknown): unknown {
  try {
    return f();
  } catch (e) {
    return "E:" + (e as Error).name + ":" + (e as Error).message;
  }
}
function arrayMethods(): unknown[] {
  const arr = [3, 1, 2];
  const out: unknown[] = [];
  out.push(arr.map(many), arr.map(one), arr.map(none));
  out.push(arr.filter(many as never), arr.find(many as never), arr.findIndex(many as never));
  out.push(arr.some(many as never), arr.every(many as never), arr.flatMap(two as never));
  out.push([...arr].sort(cmp), [...arr].sort(cmpOne as never));
  out.push(arr.reduce(red, 0), arr.reduce(red));
  out.push(Array.from(arr, many as never), Array.from("ab", many as never), Array.from(new Set([1, 2]), one as never));
  const o: unknown[] = [];
  arr.forEach(many as never);
  arr.forEach(((v: number, i: number) => o.push(i + v)) as never);
  new Map([[1, 2]]).forEach(many as never);
  new Set([1]).forEach(many as never);
  out.push(o);
  return out;
}

function json(): unknown[] {
  const out: unknown[] = [];
  const value = { a: 1, b: [2, { c: 3 }], skip: 9, s: "x" };
  out.push(JSON.stringify(value, rep as never), JSON.stringify(value, repOne as never), JSON.stringify(value, repNone as never));
  out.push(JSON.stringify(value, dflt as never), JSON.stringify(value, rest as never), JSON.stringify(value, rep as never, 2));
  out.push(JSON.stringify([1, 2], rep as never), JSON.stringify(5, rep as never), JSON.stringify("s", repOne as never));
  out.push(t(() => JSON.stringify(value, ((k: string, v: unknown, a: unknown, b: unknown) => v) as never)));
  return out;
}

export function probe(): string {
  return JSON.stringify([arrayMethods(), json()], (k, v) => (v === undefined ? "U" : v));
}
