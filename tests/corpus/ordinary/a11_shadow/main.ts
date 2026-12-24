class Array_ { static from(x: number) { return 'mine ' + x; } }
class Date { label: string; constructor(label: string) { this.label = label; } toString() { return 'D:' + this.label; } }
class Set { n = 0; add(x: number) { this.n += x; return this; } }
class Number { static parseInt(s: string) { return s + '?'; } static isInteger() { return 'maybe'; } }
function withParam(Set: new () => { add(x: number): unknown }, Date: string, parseInt: (s: string) => number) {
  const s = new Set();
  s.add(2);
  return [s, Date.length, Date + 1, parseInt('4')];
}
function withLocal(i: number) {
  const Map = [i, i + 1];
  const RegExp = { test: (s: string) => s === 'x' };
  const String = (v: number) => `#${v}`;
  return [Map.map((v) => v * 2), Map.length, RegExp.test('x'), String(i), `${i}`];
}
export function probe() {
  const out: unknown[] = [Array_.from(1), Number.parseInt('9'), Number.isInteger(), `${new Date('a')}`, new Date('b') + '', new Date('c').label];
  const a = new Set(), b = new Set();
  a.add(1).add(2);
  const c = a;
  c.add(3);
  out.push(a.n, b.n, c === a, a, withParam(Set, 'today', (s) => s.length * 7));
  for (let i = 0; i < 3; i++) out.push(withLocal(i));
  out.push(new Map([[1, 2]]).get(1), /x/.test('x'), [1, 2].map(globalThis.String));
  return JSON.stringify(out);
}
