function twice(k, v) { return typeof v === 'number' ? v * 2 : v; }
export function probe() {
  const add = (n) => (k, v) => (typeof v === 'number' ? v + n : v);
  const plus = ((n, k, v) => (k ? v + n : v)).bind(null, 5);
  const tagged = function (k, v) { return k ? this.tag : v; }.bind({ tag: 't' });
  return JSON.stringify([
    JSON.parse('[1,{"b":2}]', twice), [1, 2, 3].map((n) => JSON.parse('[1]', add(n))), JSON.parse('{"a":1}', plus), JSON.parse('{"a":1}', tagged),
    JSON.parse('5', () => 7), JSON.parse('5', String), JSON.parse('5', isNaN), JSON.parse('{"a":null,"b":1}', (k, v) => (v === null ? undefined : v)),
  ]);
}
