// J105-MA2 (CPR F1): a name declared in two blocks of a loop body. A closure in the loop over one
// block's `const` binds that declaration's value; the other block's `let` twin may be assigned.

function siblingBlocks(n: number): number[] {
  const fs: Array<() => number> = [];
  const out: number[] = [];
  for (let k = 0; k < n; k++) {
    { const v = k * 2; fs.push(() => v); }
    { let v = -k; v -= 1; out.push(v); }
  }
  for (const g of fs) out.push(g());
  return out;
}

function ifElse(xs: number[]): number[] {
  const out: number[] = [];
  const fs: Array<() => number> = [];
  for (const k of xs) {
    if (k % 2 === 1) {
      const w = k * 3;
      fs.push(() => w);
      const last = fs[fs.length - 1];
      out.push(last());
    } else {
      let w = -1;
      w *= k;
      out.push(w);
    }
  }
  for (const g of fs) out.push(g());
  return out;
}

function whileLoop(n: number): string[] {
  const fs: Array<() => string> = [];
  const out: string[] = [];
  let i = 0;
  while (i < n) {
    if (i === 1) {
      let s = "x";
      s += i;
      out.push(s);
    } else {
      const s = "c" + i;
      fs.push(() => s + "!");
    }
    i += 1;
  }
  for (const g of fs) out.push(g());
  return out;
}

function letNobodyAssigns(n: number): number[] {
  const fs: Array<() => number> = [];
  const out: number[] = [];
  for (let k = 0; k < n; k++) {
    { let t = k + 100; fs.push(() => t); }
    { let t = k; t += 10; out.push(t); }
  }
  for (const g of fs) out.push(g());
  return out;
}

function tryCatch(xs: string[]): string[] {
  const fs: Array<() => string> = [];
  const out: string[] = [];
  for (const x of xs) {
    try {
      const m = x.toUpperCase();
      fs.push(() => m);
      if (x === "b") throw new Error("bad " + x);
    } catch (e) {
      let m = "caught";
      m += ":" + x;
      out.push(m);
    }
  }
  for (const g of fs) out.push(g());
  return out;
}

export function probe(): string {
  return JSON.stringify([siblingBlocks(3), ifElse([1, 2, 3]), whileLoop(3), letNobodyAssigns(2), tryCatch(["a", "b"])]);
}
