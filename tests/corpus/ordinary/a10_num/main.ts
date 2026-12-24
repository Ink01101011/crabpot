class Stats {
  #xs: number[] = [];
  push(...x: number[]) { this.#xs.push(...x); return this; }
  get mean() { return this.#xs.reduce((a, b) => a + b, 0) / this.#xs.length; }
  get median() { const s = [...this.#xs].sort((a, b) => a - b); const m = s.length >> 1; return s.length % 2 ? s[m] : (s[m - 1] + s[m]) / 2; }
  get stdev() { const mu = this.mean; return Math.sqrt(this.#xs.reduce((a, x) => a + (x - mu) ** 2, 0) / this.#xs.length); }
  summary() { return `n=${this.#xs.length} mean=${this.mean} median=${this.median} sd=${this.stdev} min=${Math.min(...this.#xs)} max=${Math.max(...this.#xs)}`; }
}
export function probe() {
  const out: unknown[] = [new Stats().push(1, 2, 3, 4).summary(), new Stats().summary(), new Stats().push(0.1, 0.2, 0.3).summary()];
  const nums = [0, -0, 1 / 3, 1e21, 1e-7, 123456789.125, -5e-324, 2 ** 53 + 1, NaN, Infinity];
  out.push(nums.map(String), nums.map((n) => n.toFixed(2)), nums.map((n) => Math.round(n)), nums.map((n) => Math.trunc(n) | 0));
  out.push(nums.map((n) => Math.sign(n)), nums.map((n) => Number.isInteger(n)), nums.map((n) => `${n.toString()}`), nums.join(';'));
  out.push(Math.round(-2.5), Math.round(2.5), Math.floor(-0.5), 1 / Math.ceil(-0.5), -7 % 3, 7 / -0, 0.1 * 3, 100 / 3, 2 ** -1074, (1234.5678).toFixed(3), (-1.005).toFixed(2), Number.MAX_SAFE_INTEGER + 2);
  out.push(Number(''), Number(' 12 '), Number('1_000'), Number('0b11'), parseFloat('3.14abc'), parseInt('0x1F'), parseInt('z', 36), Number(null), Number(undefined), Number([]), Number(['5']), +true, '5' * 2, '5' + 2, 5 + null, null + 'x', [] + {}, 1 < 2 < 3, '10' < '9', 10 < 9);
  out.push(Number.EPSILON > 0, Number.parseFloat('-.5e1'), (25).toString(2), (-255).toString(36), Math.hypot(3, 4), Math.cbrt(27), Math.log2(8), Math.fround(1.1), Math.abs(-0));
  return JSON.stringify(out);
}
