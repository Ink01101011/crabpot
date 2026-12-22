class E extends Error {}
export function probe() {
  const vs = [new Set(), new Map(), [], new Date(0), /x/, new E('m'), new TypeError('t'), {}];
  return vs.map((v) => [v instanceof Set, v instanceof Map, v instanceof Array, v instanceof Date,
    v instanceof RegExp, v instanceof Error].map(Number).join('')).join(',');
}
