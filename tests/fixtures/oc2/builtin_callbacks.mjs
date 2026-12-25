const show = (v) => JSON.stringify(v, (k, x) => (x !== x ? 'NaN' : x));
function shadowParam(Math) { return [1, 2].map(Math.max); }
function shadowLocal() { const Number = { parseFloat: (x, i) => x + i }; return ['a', 'b'].map(Number.parseFloat); }
export function probe() {
  const xs = [3, 1.5, 4];
  const rows = [[1, 5], [7]];
  return [
    show([xs.map(Math.max), xs.map(Math.pow), xs.map(Math.imul), xs.reduce(Math.max), xs.reduce(Math.hypot), xs.reduce(Math.pow), xs.reduceRight(Math.pow)]),
    show([['1.5x', '0x10', '7'].map(Number.parseFloat), ['1.5x', '0x10', '7'].map(Number.parseInt)]),
    show([xs.filter(Number.isInteger), xs.every(Number.isFinite), xs.some(Number.isNaN), xs.find(Number.isInteger), xs.findLastIndex(Number.isInteger)]),
    show([[{ a: 1 }, { b: 2 }].map(Object.keys), [[1], 2].map(Array.isArray), [72, 105].map(String.fromCharCode), Array.from([3, 4], Math.max)]),
    show([[3, 1, 2].toSorted(Math.min), rows.map((r) => r.reduce(Math.max)), xs.map(Math.max).length + 1, xs.map(Math.max, 1)]),
    show([shadowParam({ max: (x) => x * 10 }), shadowLocal()]),
  ].join('\n');
}
