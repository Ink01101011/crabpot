// Standalone semantics probe; not a replacement for a consumer's scheduler or sort.
export function rank(x: number): number { return _rank(x); }
function _rank(x: number): number { return x + 1; }
function merge(left: number[], right: number[]): number[] {
  const merged: number[] = [];
  let leftIndex = 0;
  let rightIndex = 0;
  while (leftIndex < left.length && rightIndex < right.length) {
    if (left[leftIndex] <= right[rightIndex]) {
      merged.push(left[leftIndex++]);
    } else {
      merged.push(right[rightIndex++]);
    }
  }
  for (let index = leftIndex; index < left.length; index += 1) merged.push(left[index]);
  for (let k = rightIndex; k < right.length; k += 1) merged.push(right[k]);
  return merged;
}
function countdown(xs: number[]): unknown[] {
  const seen: unknown[] = [];
  for (let i = xs.length - 1; i > -3; i--) seen.push(xs[i]);
  return seen;
}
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
  return JSON.stringify([alias.map(r => r.v), error, JSON.stringify({z: undefined, a: null}), '🐓'.length, rank(5), _rank(JSON.parse('"a"')), merge([1, 4, 4, 9], [2, 4, 8]), countdown([10, 20, 30])]);
}
