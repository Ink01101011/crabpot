class Matrix {
  rows: number; cols: number; data: Float64Array;
  constructor(rows: number, cols: number, data?: ArrayLike<number>) {
    this.rows = rows; this.cols = cols;
    this.data = new Float64Array(rows * cols);
    if (data) this.data.set(data);
  }
  static identity(n: number) {
    const m = new Matrix(n, n);
    for (let i = 0; i < n; i++) m.data[i * n + i] = 1;
    return m;
  }
  at(r: number, c: number) { return this.data[r * this.cols + c]; }
  row(r: number) { return this.data.subarray(r * this.cols, (r + 1) * this.cols); }
  mul(o: Matrix): Matrix {
    if (this.cols !== o.rows) throw new RangeError(`shape ${this.rows}x${this.cols} * ${o.rows}x${o.cols}`);
    const out = new Matrix(this.rows, o.cols);
    for (let i = 0; i < this.rows; i++)
      for (let j = 0; j < o.cols; j++)
        out.data[i * o.cols + j] = this.row(i).reduce((s, v, k) => s + v * o.at(k, j), 0);
    return out;
  }
  pow(n: number): Matrix {
    if (n === 0) return Matrix.identity(this.rows);
    const half = this.pow(n >> 1);
    const sq = half.mul(half);
    return n & 1 ? sq.mul(this) : sq;
  }
  *[Symbol.iterator]() { for (let r = 0; r < this.rows; r++) yield [...this.row(r)]; }
}
class Image8 {
  px: Uint8ClampedArray; w: number;
  constructor(w: number, h: number) { this.w = w; this.px = new Uint8ClampedArray(w * h); }
  fill(f: (x: number, y: number) => number) { this.px.forEach((_, i) => (this.px[i] = f(i % this.w, (i / this.w) | 0))); return this; }
  histogram() { const h = new Uint32Array(4); for (const v of this.px) h[v >>> 6]++; return h; }
}
export function probe() {
  const fib = new Matrix(2, 2, [1, 1, 1, 0]);
  const p = fib.pow(40);
  const out: unknown[] = [[...p], p.at(0, 1), [...fib]];
  const r = fib.row(0);
  r[1] = 2;
  out.push(fib.at(0, 1), [...fib.pow(3)]);
  try { fib.mul(new Matrix(3, 1)); } catch (e: any) { out.push(e.message); }
  const img = new Image8(5, 4).fill((x, y) => x * 70 - y * 20 + 0.5);
  const copy = img.px.slice(), view = img.px.subarray(5, 10);
  view.reverse();
  out.push([...img.px], [...copy.subarray(5, 10)], [...img.histogram()], img.px.indexOf(255), img.px.join('-'));
  const buf = new ArrayBuffer(12);
  const dv = new DataView(buf);
  dv.setInt32(0, -2); dv.setFloat32(4, 1.1, true); dv.setUint16(8, 65535);
  out.push([...new Uint8Array(buf)], dv.getUint32(0), dv.getFloat32(4, true), dv.getInt16(8));
  const i16 = Int16Array.from([3, -1, 40000, 2], (v) => v * 2);
  out.push([...i16], [...i16.sort()], Array.from(i16.map((v) => v * 100000)), i16 instanceof Int16Array, i16.BYTES_PER_ELEMENT);
  return JSON.stringify(out);
}
