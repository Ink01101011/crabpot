// J105-FX4 row 1: every exit site a value that may be an integral float can leave by.
// `s += x` makes `s` a float accumulator, so `s` may hold `2.0` where Node has `2`.
function sum(start: number, xs: number[]): number {
  let s = start;
  for (const x of xs) s += x;
  return s;
}
export function ternaryElem(start: number, xs: number[], flag: boolean): number[] {
  let s = start;
  for (const x of xs) s += x;
  return [flag ? s : 1];
}
export function ternaryRet(start: number, xs: number[], flag: boolean): number {
  let s = start;
  for (const x of xs) s += x;
  return flag ? s : 1;
}
export function ternaryProp(start: number, xs: number[], flag: boolean): { v: number } {
  let s = start;
  for (const x of xs) s += x;
  return { v: flag ? 1 : s };
}
export function orElem(start: number, xs: number[]): number[] {
  let s = start;
  for (const x of xs) s += x;
  return [s || 7];
}
export function orRet(start: number, xs: number[]): number {
  let s = start;
  for (const x of xs) s += x;
  return s || 7;
}
export function nullishElem(start: number, xs: number[]): number[] {
  let s: number | undefined = start;
  for (const x of xs) s += x;
  return [s ?? 7];
}
export function nullishRet(start: number, xs: number[]): number {
  let s: number | undefined = start;
  for (const x of xs) s += x;
  return s ?? 7;
}
export function andRet(start: number, xs: number[]): number | boolean {
  let s = start;
  for (const x of xs) s += x;
  return xs.length > 0 && s;
}
export function pushed(start: number, xs: number[]): number[] {
  let s = start;
  for (const x of xs) s += x;
  const out: number[] = [];
  out.push(s);
  out.push(1, s);
  return out;
}
export function unshifted(start: number, xs: number[]): number[] {
  let s = start;
  for (const x of xs) s += x;
  const out: number[] = [9];
  out.unshift(s);
  return out;
}
export function spliced(start: number, xs: number[]): number[] {
  let s = start;
  for (const x of xs) s += x;
  const out: number[] = [9, 9];
  out.splice(1, 0, s);
  return out;
}
export function indexWrite(start: number, xs: number[]): number[] {
  let s = start;
  for (const x of xs) s += x;
  const out: number[] = [0, 0];
  out[0] = s;
  out[out.length] = s;
  return out;
}
export function indexAccum(xs: number[]): number[] {
  const out: number[] = [0];
  for (const x of xs) out[0] += x;
  return out;
}
export function propWrite(start: number, xs: number[]): { v: number; w: number } {
  let s = start;
  for (const x of xs) s += x;
  const o = { v: 0, w: 0 };
  o.v = s;
  o["w"] = s;
  return o;
}
export function propAccum(xs: number[]): { v: number } {
  const o = { v: 0 };
  for (const x of xs) o.v += x;
  return o;
}
export function propRead(start: number, xs: number[]): number {
  const o = { v: 0 };
  let s = start;
  for (const x of xs) s += x;
  o.v = s;
  return o.v;
}
class Box {
  v = 0;
  put(start: number, xs: number[]): void {
    let s = start;
    for (const x of xs) s += x;
    this.v = s;
  }
}
export function fieldWrite(start: number, xs: number[]): number[] {
  const b = new Box();
  b.put(start, xs);
  return [b.v];
}
export function mapSet(start: number, xs: number[]): number[] {
  let s = start;
  for (const x of xs) s += x;
  const m = new Map<string, number>();
  m.set("k", s);
  return [m.get("k") ?? -1];
}
export function mapGetRet(start: number, xs: number[]): number | undefined {
  let s = start;
  for (const x of xs) s += x;
  const m = new Map<string, number>();
  m.set("k", s);
  return m.get("k");
}
export function setAdd(start: number, xs: number[]): number[] {
  let s = start;
  for (const x of xs) s += x;
  const st = new Set<number>();
  st.add(s);
  return [...st];
}
export function mapKey(start: number, xs: number[]): number[] {
  let s = start;
  for (const x of xs) s += x;
  const m = new Map<number, string>();
  m.set(s, "v");
  return [...m.keys()];
}
export function reduced(xs: number[]): number {
  return xs.reduce((a, b) => a + b, 0);
}
export function viaCall(start: number, xs: number[]): number[] {
  return [sum(start, xs)];
}
export function shorthand(start: number, xs: number[]): { s: number } {
  let s = start;
  for (const x of xs) s += x;
  return { s };
}
export function spreadOut(start: number, xs: number[]): number[] {
  let s = start;
  for (const x of xs) s += x;
  const a = [s];
  return [...a, ...[s]];
}
export function assignExpr(start: number, xs: number[]): number[] {
  let s = start;
  for (const x of xs) s += x;
  let t = 0;
  return [(t = s)];
}
export function texts(start: number, xs: number[]): string[] {
  let s = start;
  for (const x of xs) s += x;
  return [`${s}`, String(s), JSON.stringify(s), JSON.stringify({ s }), s.toString()];
}
