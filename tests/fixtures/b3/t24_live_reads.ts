function mk(): number[] {
  return [1, 2, 3];
}

// mode 0 grows the receiver, 1 shrinks it to one element, 2 overwrites the two after it.
function disturb(xs: number[], mode: number, i: number): void {
  if (i !== 0) {
    return;
  }
  if (mode === 0) {
    xs.push(9);
  } else if (mode === 1) {
    xs.pop();
    xs.pop();
  } else {
    xs[1] = 7;
    xs[2] = 8;
  }
}

function modes(run: (xs: number[], mode: number) => unknown): unknown[] {
  const out: unknown[] = [];
  for (let mode = 0; mode < 3; mode++) {
    out.push(run(mk(), mode));
  }
  return out;
}

function grow(xs: number[], x: number): number {
  xs.push(x);
  return x;
}

export function probe(): string {
  const out: unknown[] = [];
  out.push(
    modes((xs, mode) => {
      const seen: unknown[] = [];
      const r = xs.find((x, i) => {
        disturb(xs, mode, i);
        seen.push(x);
        return false;
      });
      return [r === undefined, seen, xs.length];
    }),
  );
  out.push(
    modes((xs, mode) => {
      const seen: unknown[] = [];
      const r = xs.find((x, i) => {
        disturb(xs, mode, i);
        seen.push(x);
        return x === 7 || x === 8;
      });
      return [r, seen];
    }),
  );
  out.push(
    modes((xs, mode) => {
      const seen: unknown[] = [];
      const r = xs.findIndex((x, i) => {
        disturb(xs, mode, i);
        seen.push(x);
        return x === 8;
      });
      return [r, seen];
    }),
  );
  out.push(
    modes((xs, mode) => {
      if (mode === 1) {
        return null; // a shrinking receiver in map is refused (t26)
      }
      const seen: unknown[] = [];
      const r = xs.map((x, i) => {
        disturb(xs, mode, i);
        seen.push(x);
        return x;
      });
      return [r, seen];
    }),
  );
  out.push(
    modes((xs, mode) => {
      const seen: unknown[] = [];
      const r = xs.filter((x, i) => {
        disturb(xs, mode, i);
        seen.push(x);
        return true;
      });
      return [r, seen];
    }),
  );
  out.push(
    modes((xs, mode) => {
      const seen: unknown[] = [];
      const r = xs.some((x, i) => {
        disturb(xs, mode, i);
        seen.push(x);
        return false;
      });
      return [r, seen];
    }),
  );
  out.push(
    modes((xs, mode) => {
      const seen: unknown[] = [];
      const r = xs.every((x, i) => {
        disturb(xs, mode, i);
        seen.push(x);
        return true;
      });
      return [r, seen];
    }),
  );
  out.push(
    modes((xs, mode) => {
      const seen: unknown[] = [];
      xs.forEach((x, i) => {
        disturb(xs, mode, i);
        seen.push(x);
      });
      const total = xs.reduce((a, x, i) => {
        disturb(xs, mode, i - 1);
        return a + x;
      }, 0);
      return [seen, total];
    }),
  );
  // One-parameter callbacks that reach the receiver through a call or a write.
  out.push(
    modes((xs, mode) => {
      const r = xs.map((x) => grow(xs, x + mode));
      return [r, xs];
    }),
  );
  out.push(
    modes((xs) => {
      const r = xs.map((x) => xs.push(x));
      return [r, xs.length];
    }),
  );
  out.push(
    modes((xs) => {
      const r = xs.filter((x) => xs.pop() !== undefined && x > 0);
      return [r, xs];
    }),
  );
  out.push(
    modes((xs) => {
      const r = xs.some((x) => xs.length > 99 || x < 0);
      return [r, xs];
    }),
  );
  // A pure one-parameter callback.
  out.push(
    modes((xs) => [
      xs.map((x) => Math.abs(x) + 1),
      xs.filter((x) => Number.isInteger(x) && x > 1),
      xs.every((x) => x > 0),
      xs.some((x) => String(x) === "3"),
    ]),
  );
  return JSON.stringify(out);
}
