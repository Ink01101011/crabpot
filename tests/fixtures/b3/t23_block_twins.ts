// J105-CP1: one name declared `const` in one block and `let` in another block of the same
// function. JS gives each block its own binding; a write reaches the `let`, never the `const`.

function twinBranches(flag: boolean, n: number): string {
  if (flag) {
    const tag = "c" + n;
    return tag;
  } else {
    let tag = "l";
    tag = tag + n;
    tag += "!";
    return tag;
  }
}

function twinLoops(xs: number[]): number[] {
  const out: number[] = [];
  for (const i of xs) out.push(i * 2);
  for (let i = 0; i < xs.length; i += 1) out.push(i);
  let k = 0;
  for (const j of xs) k += j;
  for (let j = 0; j < 2; j++) k += j;
  out.push(k);
  return out;
}

function declaredLater(code: number): string {
  const parts: string[] = [];
  if (code > 0) {
    const text = "pos";
    parts.push(text);
  }
  let text: string;
  if (code > 10) text = "big";
  else if (code > 0) text = "small";
  else text = "none";
  parts.push(text);
  return parts.join("/");
}

function pairWrite(src: string): string {
  const head = src[0];
  if (head === "z") {
    const value = "inner";
    return value;
  }
  let value: string;
  let pos = 0;
  if (head === "a") {
    [value, pos] = ["A", 1];
  } else {
    [value, pos] = [src.toUpperCase(), src.length];
  }
  return value + pos;
}

function letFirstThenConst(n: number): string {
  const seen: string[] = [];
  if (n > 0) {
    let mark = n;
    mark *= 3;
    seen.push(String(mark));
  }
  const mark = -n;
  const show = (): string => "m" + mark;
  seen.push(String(mark));
  return seen.join(",") + show();
}

function unsetAfterBlock(n: number): string {
  const seen: string[] = [];
  if (n > 0) {
    const slot = n * 7;
    seen.push(String(slot));
  }
  let slot: number | undefined;
  seen.push(String(slot));
  slot = n;
  seen.push(String(slot));
  return seen.join(",");
}

function caseBlocks(kind: string): string {
  switch (kind) {
    case "a": {
      const size = 1;
      return "a" + size;
    }
    case "b": {
      let size = 2;
      size = size * 10;
      return "b" + size;
    }
    default: {
      let size = 0;
      size--;
      return "d" + size;
    }
  }
}

export function probe(): string {
  return JSON.stringify([
    twinBranches(true, 1),
    twinBranches(false, 2),
    twinLoops([3, 4]),
    declaredLater(12),
    declaredLater(3),
    declaredLater(0),
    pairWrite("abc"),
    pairWrite("a"),
    pairWrite("xy"),
    pairWrite("q"),
    pairWrite("z"),
    letFirstThenConst(2),
    letFirstThenConst(0),
    unsetAfterBlock(1),
    unsetAfterBlock(0),
    caseBlocks("a"),
    caseBlocks("b"),
    caseBlocks("z"),
  ]);
}
