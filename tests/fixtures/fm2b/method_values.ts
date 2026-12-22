// J105-FM2b row 1: a member named like a method, read as a value, where the receiver is not
// proven an instance of a compiled class with that method: the property itself.
class Cursor {
  pos: number;
  constructor(pos: number) { this.pos = pos; }
  at(i: number): number { return this.pos + i; }
  end(): number { return this.pos; }
  test(s: string): boolean { return s.length > this.pos; }
  split(): number[] { return [this.pos]; }
  toJSON(): string { return 'C' + this.pos; }
}

interface Ev { at: string; kind: string }
interface Tok { type: string; end?: string[] }
interface Tag {
  tag: string;
  test?: (v: string) => boolean;
  resolve?: (v: string, onError: (msg: string) => string) => string;
}

function lastAt(events: Ev[]): string {
  const ev = events[events.length - 1];
  return ev?.at ?? 'none';
}
function firstAt(events: Ev[]): string | undefined {
  return events[0]?.at;
}
function ends(token: Tok): string {
  if (token.end) return token.end.join('+');
  return 'no-end';
}
function pick(tags: Tag[], value: string): string {
  for (const tag of tags) if (tag.test?.(value)) return tag.tag;
  return 'none';
}
function resolveWith(tag: Tag, v: string): string {
  const seen: string[] = [];
  const r = tag.resolve?.(v, (msg) => { seen.push(msg); return 'E:' + msg; });
  const q = tag.resolve?.(v, function (msg) { return 'F:' + msg; });
  return (r ?? 'unresolved') + '/' + (q ?? '-') + '/' + seen.join(',');
}
function splitOf(input: Record<string, unknown>): unknown {
  return input['split'];
}
function jsonish(value: any): string {
  return typeof value?.toJSON === 'function' ? 'has toJSON' : 'plain';
}
function untypedEnd(x: any): unknown {
  return x.end;
}

export function probe(): string {
  const c = new Cursor(2);
  const evs: Ev[] = [{ at: '2025-01-01', kind: 'a' }, { at: '2025-02-02', kind: 'b' }];
  const tags: Tag[] = [
    { tag: 'int', test: (v) => /^[0-9]+$/.test(v), resolve: (v, onError) => (v === '7' ? onError('seven') : 'i' + v) },
    { tag: 'word', test: (v) => /^[a-z]+$/.test(v) },
    { tag: 'none-test' },
  ];
  return [
    lastAt(evs), lastAt([]), firstAt(evs), String(firstAt([])),
    ends({ type: 'scalar', end: ['a', 'b'] }), ends({ type: 'scalar' }),
    pick(tags, '42'), pick(tags, 'abc'), pick(tags, '?!'),
    resolveWith(tags[0], '7'), resolveWith(tags[0], '8'), resolveWith(tags[1], '7'),
    JSON.stringify(splitOf({ split: [1, 2] })), String(splitOf({})),
    jsonish({ toJSON: () => 1 }), jsonish({ n: 1 }), jsonish(null), jsonish(c),
    String(untypedEnd({ end: 5 })), String(untypedEnd({})),
    c.at(1), c.end(), c.test('abc'), c.split().length, c.toJSON(),
  ].join('|');
}
