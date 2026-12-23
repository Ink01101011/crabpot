export function probe() {
  const out = [];
  for (const d of [new Date(0), new Date(NaN)]) { const e = d; out.push(d.length, e.size, d.nodeType, d['length'], typeof d.byteLength, d.then, 'length' in Object(1), d?.foo, d.getTime()); }
  return out.map(String).join();
}
