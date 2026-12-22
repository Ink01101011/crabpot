const j = (v) => JSON.stringify(v);
export function probe() {
  const a = new Error('m'); a.code = 1;
  const b = new Error('m'); Object.defineProperty(b, 'code', { value: 1, enumerable: true, writable: true, configurable: true });
  const c = new TypeError('m'); Object.defineProperty(c, 'x', { value: 1 });
  const keysIn = (o) => { const ks = []; for (const k in o) ks.push(k); return j(ks); };
  return [j(a), j(Object.keys(a)), keysIn(a), j(b), j(Object.keys(b)), keysIn(b), j(Object.entries(b)), j(c), j(Object.keys(c)), j({ ...b })].join('|');
}
