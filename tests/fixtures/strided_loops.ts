// Counted loops with a stride (`j += S`), reads at `j + c`, arrays read only as values, a counted
// loop nested in another's proven copy, `throw` and array literals in the body. `probe()` answers
// one JSON-able array and `fuzz(n)` one digest over malformed JSON; tests/proven_loops.rs holds both
// to what Node printed for this file.

const WIDE = 3;
const RUN = 5;

/** A stride-5 loop over groups of numbers, each naming a run of `names`: a nested counted loop. */
export function runs(names: ArrayLike<string>, seg: unknown): unknown[] {
  if (!Array.isArray(seg) || seg.length % RUN !== 0 || !seg.every((x) => Number.isInteger(x))) {
    throw new Error('bad groups');
  }
  const n = names.length;
  const m = seg.length;
  const out: unknown[] = [];
  for (let j = 0; j < m; j += RUN) {
    const start = seg[j] as number;
    const count = seg[j + 1] as number;
    const a = seg[j + 2] as number;
    const b = seg[j + 3] as number;
    const c = seg[j + 4] as number;
    if (count < 1 || start < 0 || start + count > n) throw new Error('bad groups');
    const end = start + count;
    for (let i = start; i < end; i += 1) {
      const name = names[i]!;
      if (a) out.push([name, 'a', a]);
      if (b) out.push([name, 'b', b]);
      if (c) out.push([name, 'c', c]);
    }
  }
  return out;
}

/** A stride whose last group may run past the end: two reads compared, one stored. */
export function triples(xs: unknown[]): unknown[] {
  const m = xs.length;
  const out: unknown[] = [];
  for (let j = 0; j < m; j += WIDE) {
    const a = xs[j] as number;
    const b = xs[j + 1] as number;
    const c = xs[j + 2] as number;
    out.push([a < b, c]);
  }
  return out;
}

/** A literal stride, one read only stored (never number-checked). */
export function pairs(keys: unknown[], vals: unknown[]): unknown[] {
  const m = keys.length;
  const out: unknown[] = [];
  for (let j = 0; j < m; j += 2) {
    const k = keys[j];
    const v = vals[j + 1];
    if (k) out.push([k, v]);
  }
  return out;
}

/** An element used as an operand through a `const`: number-checked. */
export function below(xs: unknown[], cap: number): unknown[] {
  const m = xs.length;
  const out: unknown[] = [];
  for (let j = 0; j < m; j += 1) {
    const v = xs[j] as number;
    if (v < cap) out.push([j, v]);
  }
  return out;
}

/** An outer `let` a nested loop turns into a string: not carried as a number. */
export function carry(xs: number[], ys: number[]): unknown {
  const m = xs.length;
  const n = ys.length;
  let s: number = 0;
  for (let i = 0; i < m; i += 1) {
    s = s + xs[i]!;
    for (let k = 0; k < n; k += 1) {
      if (ys[k]! > 5) s = 'big' as unknown as number;
    }
  }
  return s;
}

function attempt(f: () => unknown): unknown {
  try {
    return f();
  } catch (e) {
    return ['threw', (e as Error).message];
  }
}

export function probe(): unknown[] {
  const names = ['n0', 'n1', 'n2', 'n3'];
  return [
    runs(names, [0, 2, 1, 0, 3, 2, 1, 0, 0, 1]),
    attempt(() => runs(names, [0, 5, 1, 0, 0])),
    attempt(() => runs(names, [0, 1, 1, 0])),
    attempt(() => runs(names, [0, 1, 1.5, 0, 0])),
    runs(names, JSON.parse('[-0, 1, 1, 0, 0]')),
    attempt(() => runs(names, [1152921504606846976, 1, 1, 0, 0])),
    triples([1, 2, 3, 4, 5, 6, 7]),
    triples([1, 'x', 3]),
    triples([]),
    pairs(['a', 'b', '', 'd'], [1, 'one', 2, 'two']),
    pairs(['a', 'b', 'c'], [1, 2]),
    below([1, 5, 2, -0, 9], 3),
    attempt(() => below([1, '2', 3], 3)),
    carry([1, 2, 3], [1, 9]),
    carry([1, 2, 3], [1, 2]),
  ];
}

/** A digest over seeded group arrays read from JSON text: wrong types, `null`, starts and runs out
 * of range, huge ints, `-0`, floats, lengths that are no multiple of the stride. */
export function fuzz(n: number): number {
  let seed = 4242;
  const next = (): number => {
    seed = (seed * 1103515245 + 12345) % 2147483648;
    return Math.floor(seed / 65536);
  };
  let h = 0;
  const eat = (text: string): void => {
    for (let j = 0; j < text.length; j += 1) h = (h * 31 + text.charCodeAt(j)) % 1000000007;
  };
  const odd = ['-0', '1.5', '"NaN"', '"1"', 'null', 'true', '9007199254740993', '1e300', '-1', '2.0', '1e400'];
  for (let k = 0; k < n; k += 1) {
    const names: string[] = [];
    const nn = next() % 6;
    for (let i = 0; i < nn; i += 1) names.push(`d${i}`);
    const groups = next() % 4;
    const parts: string[] = [];
    for (let g = 0; g < groups; g += 1) {
      parts.push(String(next() % 7 - 1), String(next() % 4), String(next() % 3), String(next() % 3), String(next() % 2));
    }
    if (next() % 3 === 0 && parts.length > 0) parts[next() % parts.length] = odd[next() % odd.length]!;
    if (next() % 5 === 0) parts.push(String(next() % 3));
    const text = `[${parts.join(',')}]`;
    const seg = JSON.parse(text) as unknown;
    eat(text);
    eat(JSON.stringify([
      attempt(() => runs(names, seg)),
      attempt(() => triples(seg as unknown[])),
      attempt(() => pairs(seg as unknown[], names)),
      attempt(() => below(seg as unknown[], 2)),
    ]));
  }
  return h;
}
