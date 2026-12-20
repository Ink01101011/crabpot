// J105-MA2 (CP1's cause B, the `let` side): a name declared in a block and again in its function.
// Each block declaration has its own Python local, so a closure over either one reads its own.

function constThenLet(n: number): number[] {
  const fs: Array<() => number> = [];
  if (n > 0) { const x = 1; fs.push(() => x); }
  let x = 2;
  fs.push(() => x);
  x = 3;
  return fs.map((f) => f());
}

function letThenLet(n: number): number[] {
  const fs: Array<() => number> = [];
  if (n > 0) { let y = 1; fs.push(() => y); y = 4; }
  let y = 2;
  y += 1;
  const r = fs.map((f) => f());
  r.push(y);
  return r;
}

function writerClosure(n: number): number[] {
  const fs: Array<() => number> = [];
  if (n > 0) { let y = 1; const set = (): void => { y = 2; }; set(); fs.push(() => y); }
  { const y = 0; fs.push(() => y); }
  return fs.map((f) => f());
}

function siblingBlocks(n: number): string[] {
  const fs: Array<() => string> = [];
  if (n > 1) { let s = "a"; fs.push(() => s); s += "!"; } else { const s = "b"; fs.push(() => s); }
  { let s = "c"; fs.push(() => s + s.length); s = "dd"; }
  return fs.map((f) => f());
}

function inLoop(xs: number[]): number[] {
  const fs: Array<() => number> = [];
  for (const k of xs) {
    if (k > 1) { const v = k * 10; fs.push(() => v); }
  }
  let v = -1;
  fs.push(() => v);
  v = -2;
  return fs.map((f) => f());
}

function tryCatch(raw: string): string[] {
  const fs: Array<() => string> = [];
  try {
    const m = raw.toUpperCase();
    fs.push(() => m);
    if (raw === "bad") throw new Error("no");
  } catch (e) {
    const m = "caught";
    fs.push(() => m);
  }
  let m = "after";
  fs.push(() => m);
  m += "!";
  return fs.map((f) => f());
}

function switchCase(n: number): string[] {
  const fs: Array<() => string> = [];
  switch (n) {
    case 0: { const t = "zero"; fs.push(() => t); break; }
    case 1: { let t = "one"; fs.push(() => t); t += "?"; break; }
    default: { const t = "many"; fs.push(() => t); }
  }
  let t = "end";
  fs.push(() => t);
  t = t.toUpperCase();
  return fs.map((f) => f());
}

function units(n: number): number[] {
  const out: number[] = [];
  if (n > 0) { const w = "abc"; out.push(w.charCodeAt(1)); out.push(w.length); }
  let w = "xyzw";
  out.push(w.charCodeAt(3));
  w = "q";
  out.push(w.length);
  return out;
}

export function probe(): string {
  return JSON.stringify([
    constThenLet(1), constThenLet(0),
    letThenLet(1), letThenLet(0),
    writerClosure(1),
    siblingBlocks(2), siblingBlocks(0),
    inLoop([1, 2, 3]),
    tryCatch("ok"), tryCatch("bad"),
    switchCase(0), switchCase(1), switchCase(5),
    units(1), units(0),
  ]);
}
