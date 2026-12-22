// J105-CF1: a `continue` inside a switch that needs its own loop (a mid-case `break`) still runs a
// C-style for's update and a do-while's test; a switch nested in a switch.
export function probe(): string {
  const out: string[] = [];
  for (let i = 0; i < 6; i++) {
    switch (i % 3) {
      case 0:
        if (i > 2) break;
        out.push("z" + i);
      case 1:
        if (i === 4) continue;
        out.push("o" + i);
        break;
      default:
        continue;
    }
    out.push(";");
  }
  let n = 0;
  do {
    n++;
    switch (n) {
      case 2:
        if (n === 2) continue;
        out.push("never");
      case 3:
        out.push("three");
        break;
    }
    out.push("n" + n);
  } while (n < 4);
  for (const a of [1, 2]) {
    switch (a) {
      case 1:
        switch (a + 1) {
          case 2:
            if (a === 1) break;
            out.push("inner-never");
          default:
            out.push("inner-default");
        }
        out.push("after-inner");
      case 2:
        out.push("two" + a);
    }
  }
  return JSON.stringify(out);
}
