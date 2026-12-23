import { R as I } from './ns.ts';
const M: any = Reflect;
const two = M;
const N = Number;
const O = Object;
const A = Array;
const S = String;

const add = (a: number, b: number): number => a + b;
class Own {
  has(k: string): string {
    return 'own ' + k;
  }
}

function through(p: any): any {
  return [p.has({ a: 1 }, 'a'), p.has({ a: 1 }, 'b'), p.apply(add, null, [1, 2]), p.get({ a: 5 }, 'a')];
}

function stored(p: any): any {
  const o: any = {};
  return [p.set(o, 'a', 2), o, p.ownKeys(o), p.deleteProperty(o, 'a'), o];
}

export function probe(): string {
  const L = Reflect;
  let later: any = null;
  later = Reflect;
  const lines = [
    through(M),
    through(two),
    through(I),
    through(L),
    through(later),
    through(Reflect),
    stored(M),
    stored(I),
    [L.has([7], '0'), L.has([7], 'length'), ['a', 'b'].map((k) => M.has({ a: 1 }, k))],
    // A receiver that is no namespace keeps its own `has`.
    [new Map([['a', 1]]), new Set(['a']), new Own()].map((h: any) => h.has('a')),
    [N.isInteger(3), O.keys({ a: 1 }), A.isArray([]), S.fromCharCode(65)],
  ];
  return lines.map((l) => JSON.stringify(l)).join('\n');
}
