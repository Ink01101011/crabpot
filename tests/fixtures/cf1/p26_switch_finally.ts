// J105-CF1: neighbours: a `break` of a switch and a `continue` of a loop through `try` / `finally`
// inside the switch's loop run each finally once, in order; a `return` from a case through a
// finally.
function run(xs: number[]): string {
  const log: string[] = [];
  for (const x of xs) {
    try {
      switch (x) {
        case 1:
          try {
            if (x === 1) break;
            log.push("never");
          } finally {
            log.push("inner-f" + x);
          }
        case 2:
          try {
            if (x === 2) continue;
          } finally {
            log.push("inner2-f" + x);
          }
          log.push("after2-" + x);
          break;
        default:
          log.push("default" + x);
      }
      log.push("after-switch" + x);
    } finally {
      log.push("outer-f" + x);
    }
  }
  return log.join(" ");
}

function early(x: number): string {
  try {
    switch (x) {
      case 0:
        if (x === 0) return "zero";
      default:
        return "other";
    }
  } finally {
    x = -1;
  }
}

export function probe(): string {
  return JSON.stringify([run([1, 2, 3]), early(0), early(4)]);
}
