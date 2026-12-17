// Standalone semantics probe; not a replacement for a consumer's scheduler or sort.
export function rank(x: number): number { return _rank(x); }
function _rank(x: number): number { return x + 1; }
export function oracle(): string {
  const rows = [{k: 1, v: 'a'}, {k: 0, v: 'b'}, {k: 1, v: 'c'}, {k: 0, v: 'd'}];
  const alias = rows;
  rows.sort((a, b) => a.k - b.k);
  let error: string = '';
  try {
    throw new TypeError('invalid');
  } catch (e) {
    error = e instanceof TypeError ? 'type' : 'other';
  }
  return JSON.stringify([alias.map(r => r.v), error, JSON.stringify({z: undefined, a: null}), '🐓'.length, rank(5), _rank(JSON.parse('"a"'))]);
}
