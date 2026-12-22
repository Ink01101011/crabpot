// J105-NGX (B2, M2; J105-NGR's rule: every numeric inspect option at -1, 0, a fraction, Infinity and null, on
// Array, Set and Map): maxArrayLength, maxStringLength and depth at their edges.
export function probe(): void {
  const edges = [-1, 0, 1, 1.5, 2.5, Infinity, -Infinity, null];
  const arr = [1, 2, 3];
  const holes: number[] = new Array(5);
  holes[0] = 1;
  holes[3] = 4;
  holes[4] = 5;
  for (const m of edges) {
    console.dir(arr, { maxArrayLength: m });
    console.dir(new Set(['a', 'b', 'c']), { maxArrayLength: m });
    console.dir(new Map([['a', 1], ['b', 2], ['c', 3]]), { maxArrayLength: m });
    console.dir(holes, { maxArrayLength: m });
    console.dir('abcdef', { maxStringLength: m });
    console.dir({ a: { b: { c: {} } } }, { depth: m });
  }
  console.dir('line one\nline two\nline three is long', { maxStringLength: -3, breakLength: 20 });
  const many: number[] = [];
  for (let i = 0; i < 30; i++) many.push(i * 7);
  console.dir(many, { maxArrayLength: 26.5 });
}
