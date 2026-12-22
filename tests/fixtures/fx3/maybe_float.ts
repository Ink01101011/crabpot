// J105-FX3: a value that may be an integral float, read by a Python caller as it stands.
export function accumLoop(): unknown[] {
  let s = 0;
  for (let i = 0; i < 4; i++) {
    s += 0.5;
  }
  const o: Record<string, number> = {};
  o[s] = 1;
  return [s, Object.keys(o), s === 2, JSON.stringify(s)];
}
export function accumReturn(): number {
  let s = 0;
  for (let i = 0; i < 4; i++) {
    s += 0.5;
  }
  return s;
}
export function typedSum(): number[] {
  const f = (a: number, b: number): number => a + b;
  return [f(0.25, 0.75), f(1.5, 0.5), f(0.1, 0.2)];
}
export function unannotatedSum(): number[] {
  const f = (a: number, b: number) => a + b;
  return [f(0.25, 0.75), f(-0.5, 0.5)];
}
export function blockSum(): number {
  const f = (a: number, b: number): number => {
    return a + b;
  };
  return f(0.75, 1.25);
}
export function inObject(): { v: number; w: number } {
  let s = 0.25;
  s += 0.75;
  const f = (a: number, b: number): number => a + b;
  return { v: s, w: f(0.5, 0.5) };
}
export function copied(): number[] {
  let s = 0.5;
  s += 0.5;
  const t = s;
  return [t];
}
export function notANumber(): unknown[] {
  let s = parseFloat("x");
  s += 0.5;
  return [s, String(s), Number.isNaN(s)];
}
export function infinite(): unknown[] {
  let s = 1e308;
  s += 1e308;
  let n = -1e308;
  n += -1e308;
  return [s, n, String(s)];
}
export function negativeZero(): unknown[] {
  let s = -0.5;
  s += 0.5;
  let z = -0;
  z += -0;
  return [s, Object.is(s, -0), String(s), z, Object.is(z, -0), String(z), Math.min(0, z), Object.is(Math.min(0, z), -0)];
}
export function twoTo53(): unknown[] {
  let s = 4503599627370496 * 0.5;
  s += 2251799813685248.5;
  let t = 4503599627370495.5;
  t += 4503599627370496.5;
  let u = 9007199254740992 * 0.5;
  u += 9007199254740992 * 1.5;
  return [s, t, u, String(u), Number.isSafeInteger(t)];
}
export function e21(): unknown[] {
  let s = 5e20;
  s += 5e20;
  return [s, String(s)];
}
export function notIntegral(): number[] {
  let s = 0.1;
  s += 0.2;
  let t = 1.5;
  t += 0.25;
  return [s, t];
}
export function onePath(flag: boolean): unknown[] {
  let r = 1;
  if (flag) {
    r = 0.25;
    r += 0.75;
  }
  return [r, typeof r, r === 1];
}
export function onePathReturn(flag: boolean): number {
  let r = 1;
  if (flag) {
    r = 0.25;
    r += 0.75;
  }
  return r;
}
export function extremes(): number[] {
  let z = 0.5;
  z += 0.5;
  return [Math.max(z, 0.5), Math.min(z, 3), Math.max(Number.NaN, z), Math.max(z, 0.25) + 0.5];
}
export function mapped(xs: number[]): number[] {
  return xs.map((x) => x + x);
}
export function strings(): string[] {
  let t = "a";
  t += "b";
  const f = (a: string, b: string): string => a + b;
  return [t, f("x", "y")];
}
export function bigints(): bigint[] {
  let b = 1n;
  b += 2n;
  return [b];
}
export function closureAccum(): number[] {
  let s = 0;
  const add = (x: number): void => {
    s += x;
  };
  add(0.5);
  add(0.5);
  return [s];
}
export function arrowBody(): number {
  let s = 0.5;
  s += 1.5;
  const read = (): number => s;
  return read();
}
export function accumulate(xs: number[]): number[] {
  let s = 0;
  for (const x of xs) s += x;
  return [s];
}
export function* yielded(): Generator<number> {
  let s = 0;
  for (let i = 0; i < 2; i++) s += 0.5;
  yield s;
  const f = (a: number, b: number): number => a + b;
  yield f(0.5, 0.5);
  yield 0.5;
}
