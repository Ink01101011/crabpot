class Node1 { next = null; }
class Own { constructor() { this.self = this; } }
export function probe() {
  const out = [];
  const put = (f) => { try { out.push(f()); } catch (e) { out.push(e instanceof TypeError && String(e.message).startsWith('Converting circular structure to JSON') ? 'cycle' : e.name); } };
  const n = new Node1(); n.next = n;
  const far = new Node1(); far.next = { back: [far] };
  const plain = {}; plain.p = plain;
  const list = []; list.push([list]);
  for (const v of [n, far, plain, list, { x: [far] }, new Own()]) { put(() => JSON.stringify(v)); put(() => JSON.stringify(v, null, 1)); }
  const shared = new Node1();
  put(() => JSON.stringify({ a: shared, b: [shared, shared] }));
  put(() => JSON.stringify(new Node1()));
  return out.join('\n');
}
