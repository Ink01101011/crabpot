const log = (...a) => console.log(a.map((x) => typeof x === 'string' ? x : show(x)).join(' '));
function show(x) {
  if (x instanceof Error) return `${x.name}: ${x.message}`;
  if (typeof x === 'function') return `[function ${x.name}]`;
  if (x === undefined) return 'undefined';
  if (typeof x === 'bigint') return `${x}n`;
  if (typeof x === 'symbol') return x.toString();
  if (x instanceof Promise) return '[promise]';
  try { return JSON.stringify(x, (k, v) => v instanceof Error ? `${v.name}: ${v.message}` : v === undefined ? '<undefined>' : v); } catch (e) { return String(x); }
}
Promise.allSettled([1, Promise.resolve(2), Promise.reject(new Error('three')), { then(r) { r(4); } }]).then((v) => {
  for (const x of v) log(Object.keys(x).join(','), x.status, 'value' in x ? x.value : x.reason);
});
Promise.allSettled([]).then((v) => log('empty', v));
log('sync end');
