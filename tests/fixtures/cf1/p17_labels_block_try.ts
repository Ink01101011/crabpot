// J105-CF1: a labelled block left by `break L`; a label on an `if` and on a switch; `break L` out
// of two loops through `try` / `finally` (each finally runs once, innermost first).
export function probe(): string {
  const out: string[] = [];
  for (const n of [1, 2, 3]) {
    block: {
      out.push("in" + n);
      if (n === 2) break block;
      out.push("mid" + n);
      if (n === 3) {
        break block;
      }
      out.push("end" + n);
    }
    out.push("after" + n);
  }
  check: if (out.length > 0) {
    out.push("if");
    for (const z of [1, 2]) {
      if (z === 2) break check;
      out.push("z" + z);
    }
    out.push("never");
  }
  try {
    outer: for (const a of [1, 2]) {
      try {
        for (const b of [1, 2]) {
          try {
            if (a === 2 && b === 1) break outer;
            out.push(`ab${a}${b}`);
          } finally {
            out.push(`f1-${a}${b}`);
          }
        }
      } finally {
        out.push(`f2-${a}`);
      }
    }
  } finally {
    out.push("f3");
  }
  sw: switch (out.length % 2) {
    case 0:
    case 1:
      for (const q of [1, 2, 3]) {
        if (q === 2) break sw;
        out.push("q" + q);
      }
      out.push("never-sw");
  }
  free: {
    out.push("free");
  }
  for (const c of [1, 2]) {
    inner: {
      if (c === 1) continue;
      out.push("c" + c);
      break inner;
    }
    out.push("c-after" + c);
  }
  return JSON.stringify(out);
}
