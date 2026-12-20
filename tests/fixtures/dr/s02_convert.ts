// DR20 (#48): every conversion of a function to a string, on each kind the sidecar identifies.
import { libFn, libArrow } from "./s02_lib.ts";

interface Shape {
  size: number;
}

function declared(a: number, b?: string): number {
  // a comment inside
  return a + 1;
}

const arrow = (x: number): number => x * 2;

function dflt(a: string): string {
  return a + "!";
}

export default dflt;

class Fields {
  count = 1;
  label: string = "x";
  bump(): number {
    return this.count + 1;
  }
}

class Sized implements Shape {
  size = 3;
}

function show(f: any): string {
  const parts: string[] = [];
  parts.push(String(f));
  parts.push(`${f}`);
  parts.push("" + f);
  parts.push(String(1 + f));
  parts.push([f, f].join("|"));
  parts.push(f.toString());
  parts.push(String(String(f).length));
  return JSON.stringify(parts);
}

// The kinds that sit at module level: a mypyc build still names them (DR20.7).
export function probeModule(): string {
  const out: string[] = [];
  out.push(show(declared));
  out.push(show(arrow));
  out.push(show(dflt));
  out.push(show(Fields));
  out.push(show(Sized));
  out.push(show(libFn));
  out.push(show(libArrow));
  return JSON.stringify(out);
}

// Arrows nested in a function, one in each branch of two `if`s: a mypyc build refuses them.
export function probeNested(flag: boolean = true): string {
  const out: string[] = [];
  if (flag) {
    const inThen = (v: number): number => v - 1;
    out.push(show(inThen));
  } else {
    const inElse = (w: string): string => w + w;
    out.push(show(inElse));
  }
  if (!flag) {
    const inOther = (v: number): number => v + 100;
    out.push(show(inOther));
  } else {
    const inOtherElse = (w: string): string => w.trim();
    out.push(show(inOtherElse));
  }
  return JSON.stringify(out);
}

export function probe(): string {
  return JSON.stringify([probeModule(), probeNested(true)]);
}
