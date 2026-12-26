// A length or a count that comes from data, past what V8 gives a string or an array. No value here is ever built.
const MAX = 536870888;
const OPS: [string, () => unknown][] = [
  ['repeat', () => ['x'.repeat(2000).length, 'ab'.repeat(0), ''.repeat(MAX * 8) === '', ''.repeat(1e300) === '', 'é'.repeat(3)].join()],
  ['repeat, one past', () => 'x'.repeat(MAX + 1)],
  ['repeat, far past', () => 'x'.repeat(1e10)],
  ['repeat, further', () => 'x'.repeat(1e300)],
  ['repeat of three', () => 'abc'.repeat(178956963)],
  ['repeat of an astral character', () => '\u{1F600}'.repeat(268435445)],
  ['repeat, a text', () => 'x'.repeat('99999999999' as any)],
  ['repeat, no count', () => 'x'.repeat(-1)],
  ['repeat, a long text', () => 'x'.repeat('9'.repeat(400) as any)],
  ['repeat, infinite', () => 'x'.repeat(Infinity)],
  ['padStart', () => ['x'.padStart(2000).length, 'x'.padStart(1e10, ''), 'abc'.padStart(2, 'y')].join()],
  ['padStart, one past', () => 'x'.padStart(MAX + 1)],
  ['padEnd, far past', () => 'x'.padEnd(1e10, 'ab')],
  ['padEnd, infinite', () => 'x'.padEnd(Infinity, '\u{1F600}')],
  ['join', () => [new Array(5000).fill('ab').join('-').length, new Array(5000).join('é').length, [1, null, undefined, 'x'].join('+')].join()],
  ['join, the glue', () => new Array(1000000).fill('').join('x'.repeat(1000))],
  ['join, holes', () => new Array(1000000).join('x'.repeat(1000))],
  ['join, the items', () => new Array(10000).fill('x'.repeat(100000)).join('')],
  ['join, numbers', () => new Array(10000).fill(7).join('x'.repeat(100000))],
  ['join, one long item first', () => ['x'.repeat(200000), ...new Array(5000).fill('y')].join('').length],
  ['replaceAll', () => ['a-a'.replaceAll('a', 'bc'), 'x'.repeat(30000).replaceAll('y', 'z'.repeat(30000)).length, 'ab'.replaceAll('', '-')].join()],
  ['replaceAll, too long', () => 'a'.repeat(1000000).replaceAll('a', 'x'.repeat(1000))],
  ['an array filled', () => new Array(3).fill(1).join()],
  ['an array filled, too long', () => new Array(134217729).fill(0)],
  ['an array filled, no length', () => new Array(4294967296).fill(0)],
];

export function probe(): string {
  const out: string[] = [];
  for (const [name, op] of OPS) {
    try {
      out.push(`${name}: ${String(op())}`);
    } catch (e: any) {
      out.push(`${name}: ${e instanceof RangeError} ${e.name}: ${e.message}`);
    }
  }
  return out.join('\n');
}
