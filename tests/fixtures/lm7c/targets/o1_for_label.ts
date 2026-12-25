function run(): any { const out: any[] = []; outer: for (const [w] of [['a'], ['b'], ['c']]) { for (const [z] of [[1], [2]]) { if (w === 'b') continue outer; out.push(w, z); } } return out; }
export function probe(): string {
  return JSON.stringify(run());
}
