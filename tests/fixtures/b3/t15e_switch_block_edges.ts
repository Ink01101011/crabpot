const calls: string[] = [];
function tag(s: string, v: number): number {
  calls.push(s);
  return v;
}

function names(n: number): string {
  switch (n) {
    case 1: {
      const x = "one";
      return x;
    }
    case 2: {
      const x = 2;
      return `two${x}`;
    }
    default: {
      let x = n * 2;
      x += 1;
      return `d${x}`;
    }
  }
}

function lastNoBreak(n: number): string[] {
  const out: string[] = [];
  switch (n) {
    case 1:
      out.push("one");
      break;
    case 2:
      out.push("two");
  }
  out.push("after");
  return out;
}

function lastBlock(n: number): string[] {
  const out: string[] = [];
  switch (n) {
    case 1:
      out.push("one");
      break;
    default: {
      const y = n + 1;
      out.push(`y${y}`);
    }
  }
  out.push("end");
  return out;
}

function lazy(n: number): string {
  calls.splice(0, calls.length);
  let r = "none";
  switch (n) {
    case tag("a", 1):
      r = "A";
      break;
    case tag("b", 2):
    case tag("c", 3):
      r = "BC";
      break;
    default:
      r = "D";
  }
  return `${r}:${calls.join("")}`;
}

function strict(x: unknown): string {
  switch (x) {
    case 1:
      return "num1";
    case "1":
      return "str1";
    case 0:
      return "zero";
    case NaN:
      return "nan";
    case null:
      return "null";
    case undefined:
      return "undef";
    case true:
      return "true";
    default:
      return "other";
  }
}

function loops(xs: number[]): string[] {
  const out: string[] = [];
  for (const x of xs) {
    switch (x) {
      case 1: {
        out.push("skip");
        continue;
      }
      case 2: {
        for (let i = 0; i < 5; i++) {
          if (i === 2) break;
          out.push(`i${i}`);
        }
        out.push("after-inner");
        break;
      }
      default: {
        out.push(`d${x}`);
      }
    }
    out.push(`end${x}`);
  }
  return out;
}

function closures(xs: number[]): string[] {
  const fs: Array<() => string> = [];
  for (const x of xs) {
    switch (x % 2) {
      case 0: {
        const even = `even${x}`;
        fs.push(() => even);
        break;
      }
      default: {
        const odd = `odd${x}`;
        fs.push(() => odd);
      }
    }
  }
  return fs.map((f) => f());
}

function sameNameClosures(n: number): string {
  switch (n) {
    case 0: {
      const label = "zero";
      const f = () => label;
      return f();
    }
    default: {
      const label = `n${n}`;
      const f = () => label;
      return f();
    }
  }
}

function ownLet(n: number): number {
  switch (n) {
    case 1:
      let a = 10;
      a += 1;
      return a;
    case 2:
      const b = 20;
      return b + 1;
    default:
      return 0;
  }
}

export function probe(): string {
  return JSON.stringify([
    names(1), names(2), names(5),
    lastNoBreak(1), lastNoBreak(2), lastNoBreak(3),
    lastBlock(1), lastBlock(4),
    lazy(1), lazy(2), lazy(3), lazy(9),
    [1, "1", 0, -0, NaN, null, undefined, true, 2].map(strict),
    loops([1, 2, 3]),
    closures([1, 2, 3, 4]),
    sameNameClosures(0), sameNameClosures(7),
    ownLet(1), ownLet(2), ownLet(3),
  ]);
}
