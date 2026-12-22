// J105-NGX (Q-P6-4): process.versions and process.release are the pinned Node v26.13.0's: read-only properties
// (a strict-mode assignment throws), extensible, keys in Node's order, JSON and console.log as Node.
export function probe(): void {
  const v = process.versions as any;
  const r = process.release as any;
  console.log(v.node, v.v8, v.uv, v.icu, v.unicode, r.name, r.lts, typeof v, v === process.versions);
  console.log(Object.keys(v).length, Object.keys(r).join(','), 'node' in v, 'nope' in v, v.nope);
  for (const [o, k] of [[v, 'node'], [r, 'name']] as [any, string][]) {
    try {
      o[k] = 'x';
      console.log('assigned', o[k]);
    } catch (e) {
      console.log((e as Error).name, (e as Error).message);
    }
  }
  try {
    (process as any).versions = {};
  } catch (e) {
    console.log((e as Error).name, (e as Error).message);
  }
  v.extra = 'x';
  console.log(v.extra, Object.keys(v).slice(-2), Object.hasOwn(v, 'extra'), Object.hasOwn(v, 'toString'));
  delete v.extra;
  console.log(JSON.stringify(r));
  console.log(r);
  console.log(JSON.stringify(v).length);
}
