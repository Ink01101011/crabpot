// J105-PT102: counted loops that write bytes at whole-number places (tests/int_loop_writes.rs). `probe()` and
// `fuzz(n)` are run by Node v26.13.0 (int_loop_writes.node.txt) and by the compiled module.

/** The PNG predictors, a tag before each row; `out` starts with a row of zeros. */
export function unfilter(data: Uint8Array, rows: number, width: number, pixel: number): Uint8Array {
  const out = new Uint8Array((rows + 1) * width);
  for (let row = 0; row < rows; row += 1) {
    const from = row * (width + 1) + 1;
    const to = (row + 1) * width;
    const tag = data[from - 1]!;
    if (tag === 1) {
      for (let i = 0; i < width; i += 1) {
        const left = i < pixel ? 0 : out[to + i - pixel]!;
        out[to + i] = data[from + i]! + left;
      }
    } else if (tag === 2) {
      for (let i = 0; i < width; i += 1) out[to + i] = data[from + i]! + out[to + i - width]!;
    } else if (tag === 3) {
      for (let i = 0; i < width; i += 1) {
        const left = i < pixel ? 0 : out[to + i - pixel]!;
        out[to + i] = data[from + i]! + ((left + out[to + i - width]!) >> 1);
      }
    } else if (tag === 4) {
      for (let i = 0; i < width; i += 1) {
        const a = i < pixel ? 0 : out[to + i - pixel]!;
        const b = out[to + i - width]!;
        const c = i < pixel ? 0 : out[to + i - width - pixel]!;
        const pa = Math.abs(b - c);
        const pb = Math.abs(a - c);
        const pc = Math.abs(a + b - c - c);
        out[to + i] = data[from + i]! + (pa <= pb && pa <= pc ? a : pb <= pc ? b : c);
      }
    } else {
      for (let i = 0; i < width; i += 1) out[to + i] = data[from + i]!;
    }
  }
  return out.subarray(width);
}

/** The first row has none above it, and the first bytes nothing to their left. */
export function firstRow(data: Uint8Array, rows: number, width: number): Uint8Array {
  const out = Buffer.alloc(rows * width);
  for (let row = 0; row < rows; row++) {
    const to = row * width;
    for (let i = 0; i < width; i++) {
      const up = row > 0 ? out[to + i - width]! : 1;
      const left = i !== 0 ? out[to + i - 1]! : 2;
      out[to + i] = data[to + i]! ^ (up + left);
    }
  }
  return out;
}

/** Two names may be one buffer: what a turn writes, a later one reads. */
export function lag(from: Uint8Array, to: Uint8Array, back: number, n: number): void {
  for (let i = back; i < n; i++) to[i] = from[i - back]! + 1;
}

export function ahead(from: Uint8Array, to: Uint8Array, by: number, n: number): void {
  for (let i = 0; i < n; i++) to[i] = from[i + by]!;
}

/** A place before the start: `undefined`, and NaN is the byte 0. */
export function before(b: Uint8Array, back: number, n: number): Uint8Array {
  for (let i = 0; i < n; i++) b[i] = b[i - back]! + 1;
  return b;
}

export function low(b: Uint8Array, seed: number): Uint8Array {
  for (let i = 0; i < b.length; i++) b[i] = seed - i * 1000;
  return b;
}

export function compound(b: Uint8Array, k: number): Uint8Array {
  for (let i = 1; i < b.length; i++) {
    b[i]! += b[i - 1]!;
    b[i - 1]! ^= 0x5a;
    b[i]! -= k;
    b[i]!++;
    b[i]! <<= 1;
  }
  return b;
}

export function wraps(b: Uint8Array): number[] {
  let h = 0;
  for (let i = 0; i < b.length; i++) {
    h = (h * 31 + b[i]!) | 0;
    b[i] = h >> 3;
  }
  return [h, ...b];
}

export function closure(b: Uint8Array): number[] {
  const out = new Uint8Array(b.length);
  const get = () => out[1];
  const seen: unknown[] = [get()];
  for (let i = 0; i < b.length; i++) out[i] = b[i]! + 1;
  seen.push(get());
  const fill = () => {
    for (let i = 0; i < b.length; i++) out[i] = b[i]! + 2;
  };
  fill();
  seen.push(get());
  return seen as number[];
}

export function leaves(b: Uint8Array, rows: number, width: number, stop: number): number {
  for (let row = 0; row < rows; row++) {
    if (b[row * width] === stop) return row;
    for (let i = 0; i < width; i += 2) {
      if (b[row * width + i] === stop) break;
      if (b[row * width + i] === 9) continue;
      b[row * width + i] = row + i;
    }
  }
  return -1;
}

/** The variables' names again: a sibling block, an inner loop, a parameter. */
export function names(b: Uint8Array, abs: number, len: number, range: number, memoryview: number): Uint8Array {
  const isinstance = new Uint8Array(b.length + range);
  for (let type = 0; type < range; type++) {
    {
      const at = type + 1;
      isinstance[at] = abs;
    }
    {
      const at = type;
      isinstance[at] = len;
    }
    for (let i = 0; i < b.length; i++) isinstance[type + i]! ^= Math.abs(b[i]! - memoryview);
    for (let i = 1; i < b.length; i++) isinstance[type + i]! += i;
  }
  return isinstance;
}

export function ownMath(b: Uint8Array, Math: { abs(n: number): number }): Uint8Array {
  for (let i = 0; i < b.length; i++) b[i] = Math.abs(b[i]!);
  return b;
}

export function deep(b: Uint8Array, d: number): Uint8Array {
  for (let i = d; i < b.length; i++) b[i] = b[i - d]! + d;
  return d > 0 ? deep(b, d - 1) : b;
}

export function planes(b: Uint8Array, count: number, sum: number): number {
  let n = sum;
  for (let k = 0; k < count; k++) {
    let part = 0;
    for (let i = 0; i < 16; i++) part = (part + b[k * 16 + i]!) & 0xffff;
    b[k * 16] = part;
    n += part;
  }
  return n;
}

/** The outer loop's stretch of `b` is read after the inner loop cut its own; a constant of one block, then another's. */
export function both(b: Uint8Array, w: number, q: number): Uint8Array {
  for (let i = 0; i < w; i++) {
    for (let j = 0; j < w; j++) {
      const at = q * i;
      b[at + j]! += 3;
    }
    if (i > q) {
      const at = i * w;
      b[at]! ^= 1;
    }
    for (let j = 0; j < w; j++) b[i * w + j]! += b[i + w]!;
    b[i + w] = b[i + w]! + i;
  }
  return b;
}

const attempt = (f: () => unknown): string => {
  try {
    const v = f();
    return Object.is(v, -0) ? '-0' : v === undefined ? 'undefined' : (JSON.stringify(v) ?? 'none');
  } catch (e) {
    return `${(e as Error).name}: ${(e as Error).message}`;
  }
};

export function probe(): unknown {
  const any = (v: unknown): any => v;
  const out: unknown[] = [];
  const fresh = (): Uint8Array => Uint8Array.from([5, 9, 0, 255, 128, 7, 1, 254]);
  // Two names of one buffer, both ways round.
  for (const back of [0, 1, 2, 3]) {
    const b = fresh();
    lag(b, b, back, b.length);
    const c = fresh();
    lag(c.subarray(1), c, back, 7);
    const d = fresh();
    ahead(d, d.subarray(1), back, 7 - back);
    out.push([...b], [...c], [...d]);
  }
  // Past the end: a write is dropped, a read is undefined; before the start too.
  for (const [back, n] of [[1, 12], [-1, 8], [-1, 7], [9, 8], [0, 0], [1.5, 6], [NaN, 4], [2, Infinity]] as const) {
    if (n === Infinity) continue;
    const b = fresh();
    const to = fresh();
    out.push(attempt(() => lag(b, to, back, n)), [...to]);
    out.push(attempt(() => ahead(b, to, back, n)), [...to]);
  }
  for (const seed of [0, 70000, -5, 2 ** 31, 2 ** 53, -(2 ** 52), 1.5, -0, NaN, Infinity, any('7'), any(null)]) out.push([...low(fresh(), seed)]);
  for (const k of [0, 3, -300, 0.5, 2 ** 40]) out.push([...compound(fresh(), k)]);
  for (const [back, n] of [[0, 8], [1, 8], [3, 5], [-1, 7], [-1, 8]] as const) out.push([...before(fresh(), back, n)]);
  out.push(wraps(fresh()), closure(fresh()));
  // Other values behind the annotation.
  const list = [1, 2, 3, 4];
  out.push(attempt(() => lag(any(list), any(list), 1, 6)), list);
  const plain: number[] = [300, -1, 2.5];
  out.push(attempt(() => low(any(plain), 5)), plain);
  const wide = new Uint32Array([1, 2, 3, 4]);
  out.push(attempt(() => ahead(any(wide), any(wide), 1, 3)), attempt(() => any(wide)[2]));
  out.push(attempt(() => lag(any('abcd'), any(list), 1, 3)), list);
  out.push(attempt(() => lag(any(null), any(list), 1, 3)), attempt(() => lag(any(list), any(undefined), 1, 3)));
  for (const stop of [0, 7, 128, 77]) {
    const b = Uint8Array.from([5, 9, 0, 255, 128, 7, 1, 254, 9, 3, 2, 1]);
    out.push(leaves(b, 3, 4, stop), [...b]);
    out.push(leaves(b, 4, 4, stop), leaves(b, 2, 9, stop), [...b]);
  }
  out.push([...names(fresh(), 1, 2, 3, 4)], [...names(fresh(), -1, 2.5, 2, 300)], [...names(fresh(), 1, 2, 0, 4)]);
  out.push([...ownMath(fresh(), { abs: (n) => n * 2 + 1 })]);
  out.push([...deep(fresh(), 3)]);
  const square = (): Uint8Array => Uint8Array.from({ length: 30 }, (_, k) => k * 11);
  for (const [w, q] of [[5, 5], [5, 1], [4, 7], [5, 0], [6, 2], [3, 2]] as const) out.push([...both(square(), w, q)]);
  const p = Uint8Array.from({ length: 40 }, (_, k) => k * 7);
  out.push(planes(p, 2, 0.5), planes(p, 3, 1), planes(p, 2, -(2 ** 53)), [...p]);
  const data = Uint8Array.from({ length: 60 }, (_, k) => (k % 12 === 0 ? k / 12 : k * 37));
  for (const [rows, width, pixel] of [[5, 11, 3], [5, 11, 20], [5, 11, 0], [6, 11, 1], [2, 0, 1], [0, 5, 1], [5, 11, -1], [4, 14, 2]] as const) {
    out.push([...unfilter(data, rows, width, pixel)]);
    out.push([...firstRow(data, rows, width)]);
  }
  return out;
}

export function fuzz(rounds: number): string {
  let x = 4242;
  const next = (n: number): number => {
    x = (x * 1103515 + 12345) % 2147483648;
    return Math.floor(x / 65536) % n;
  };
  let h = 7;
  const add = (b: Uint8Array): void => {
    for (let i = 0; i < b.length; i++) h = (h * 33 + b[i]!) % 4294967291;
  };
  for (let r = 0; r < rounds; r++) {
    const width = next(25);
    const rows = next(6);
    const data: number[] = [];
    for (let row = 0; row < rows; row++) {
      data.push(next(6));
      for (let i = 0; i < width; i++) data.push(next(3) === 0 ? next(4) : next(256));
    }
    const b = Uint8Array.from(next(9) === 0 ? data.slice(0, -1) : data);
    add(unfilter(b, rows, width, next(7)));
    add(firstRow(b, rows, width));
    const shared = b.subarray(next(4));
    lag(b, shared, next(5), next(40));
    ahead(shared, b, next(5), next(40));
    add(b);
    add(compound(b, next(500)));
    add(deep(b, next(4)));
    if (b.length > 2) add(both(b, next(7), next(8)));
    h = (h + leaves(b, rows, width, next(9))) % 4294967291;
    add(b);
  }
  return `${rounds} ${h}`;
}
