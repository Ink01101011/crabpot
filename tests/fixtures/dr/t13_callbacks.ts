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
function fr(a: any, ...rest: any[]): string {
  return a + "[" + rest.map((x) => typeof x).join(",") + "]";
}
function fr2(a: any, b: any = 7, ...rest: any[]): string {
  return a + "/" + b + "[" + rest.length + "]";
}
function frOnly(...all: any[]): string {
  return "all" + all.length;
}
function frCmp(a: any, b: any, ...rest: any[]): number {
  return a - b + rest.length;
}
function frRed(acc: any, ...rest: any[]): any {
  return acc + rest.length;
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

function rests(): unknown[] {
  const arr = [10, 20, 30];
  const out: unknown[] = [];
  for (const f of [0]) {
    out.push(arr.map(fr), arr.map(fr2), arr.map(frOnly), arr.filter(fr as never), arr.find(fr as never), arr.findIndex(frOnly as never));
    out.push(arr.some(fr as never), arr.every(fr as never), arr.flatMap(fr as never), arr.flatMap(frOnly as never));
    out.push([...arr].sort(frCmp), arr.reduce(frRed, 0), arr.reduce(frRed as never), arr.reduce(fr as never, ""));
    out.push(Array.from(arr, fr as never), Array.from(new Set([5]), fr as never), Array.from("ab", frOnly as never));
    const o: unknown[] = [];
    arr.forEach(((v: number, ...r: unknown[]) => o.push(r.length)) as never);
    arr.forEach(fr as never);
    new Map([[1, 2]]).forEach(fr as never);
    new Set([1]).forEach(frOnly as never);
    out.push(o, Object.entries({ a: 1 }).map(fr as never), f);
  }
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
  return JSON.stringify([arrayMethods(), rests(), json()], (k, v) => (v === undefined ? "U" : v));
}
