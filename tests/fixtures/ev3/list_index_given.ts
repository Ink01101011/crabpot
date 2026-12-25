// J105-EV3: probes of `list_index_given`; the answers beside it are Node v26.13.0's.
type P = { value: any };
function put(r: any, final: P, index: number): void { final.value[index] = r; }
// hl-cond
function p0(): string {
  const out: any[] = []; for (const memo of [null, { alloc: (x: any): any => ['z', x] }]) { const payload: P = { value: 1 }; payload.value = memo ? memo.alloc(1) : []; put('c', payload, 2); out.push(payload.value.length, 1 in payload.value, payload.value); }
  return JSON.stringify(out);
}
// hl-literal
function p1(): string {
const p: P = { value: [] }; put('c', p, 1); const q: P = { value: [] as number[] }; put(5, q, 0); const w: P = { value: [] }; w.value.push(1, 2); put(9, w, 4); w.value.length = 3; return JSON.stringify([p, q, p.value.length, q.value.concat([1]), w, [...w.value].length]); }
type P = { value: any; n: number };
function put2x(r: any, final: P, index: number): void { final.value[index] = r; }
// hl-prop
function p2(): string {
  const payload: P = { value: 1, n: 0 }; payload.value = []; put2x('c', payload, 2); const mid = [payload.value.length, 0 in payload.value, payload.value[0] === undefined, JSON.stringify(payload)];
  payload.value[0] = 'a'; payload.value[1] = 'b'; return JSON.stringify([mid, payload.value, payload.value.join('-'), payload.value.map((x: any) => x + 1), payload.value.length + 1, Array.isArray(payload.value)]);
}
export function probe(): string {
  return [
    'hl-cond ' + p0(),
    'hl-literal ' + p1(),
    'hl-prop ' + p2(),
  ].join('\n');
}
