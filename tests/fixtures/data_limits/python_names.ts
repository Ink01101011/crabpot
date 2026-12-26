// Keys of data that are names of Python's own: a property as any other.
class Plain {
  x = 1;
}
class Own extends Error {
  code = 'c';
}
const NAMES: string[] = JSON.parse(
  '["args","with_traceback","add_note","__cause__","__context__","__suppress_context__","__notes__","__traceback__",' +
    '"__dict__","__class__","__weakref__","_x"]',
);
const VALUES: any[] = [['p', 1], 7];

function caught(): any {
  try {
    throw new RangeError('r');
  } catch (e) {
    return e;
  }
}

function madeClass(): any {
  class Made {}
  return Made;
}

const MAKERS: [string, () => any][] = [
  ['an Error', () => new Error('m')],
  ['an Error with a cause', () => new TypeError('m', { cause: 1 })],
  ['a caught Error', caught],
  ['an Error of a class', () => new Own('m')],
  ['an AggregateError', () => new AggregateError([1], 'm')],
  ['an instance', () => new Plain()],
  ['a function', () => (a: number) => a],
  ['a class', madeClass],
];

function tell(o: any, k: string): string {
  return [JSON.stringify(o[k]), k in o, Object.keys(o).includes(k), Object.keys(o).length].join(' ');
}

const WAYS: [string, (o: any, k: string, v: any) => string][] = [
  ['set', (o, k, v) => ((o[k] = v), tell(o, k))],
  ['set twice', (o, k, v) => ((o[k] = v), (o[k] = [v]), (o.last = 1), tell(o, k))],
  ['assign', (o, k, v) => (typeof o === 'function' ? 'no' : (Object.assign(o, JSON.parse(JSON.stringify({ [k]: v }))), tell(o, k)))],
  ['define', (o, k, v) => {
    if (typeof o === 'function') return 'no';
    Object.defineProperty(o, k, { value: v, enumerable: false, configurable: true, writable: true });
    return tell(o, k);
  }],
  ['thrown', (o, k, v) => {
    o[k] = v;
    const alias = o;
    try {
      throw o;
    } catch (e: any) {
      return `${e === alias} ${tell(e, k)} ${e.message}`;
    }
  }],
];

export function probe(): string {
  const out: string[] = [];
  for (const [what, make] of MAKERS) {
    for (const [way, write] of WAYS) {
      for (const k of NAMES) {
        out.push(`${what}, ${way}, ${k}: ${VALUES.map((v) => write(make(), k, v)).join('; ')}`);
      }
    }
    const untouched = make();
    out.push(`${what}: ${NAMES.filter((k) => k in untouched || untouched[k] !== undefined).join()}`);
  }
  for (const v of ['s', 5, 1.5, true, 10n] as any[]) {
    const k = NAMES[0].replace('args', '__proto__');
    v[k] = 7;
    out.push(`${typeof v}: ${v}`);
  }
  (process.env as any)[NAMES[0].slice(4)] = 'x';
  out.push(`no name: ${process.env[NAMES[0].slice(4)]}`);
  return out.join('\n');
}
