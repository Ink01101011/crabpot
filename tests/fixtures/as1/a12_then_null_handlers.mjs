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
Promise.reject(new Error('x')).then(null, (e) => log('then(null,f)', e));
Promise.resolve(3).then(5, 6).then((v) => log('non-callable pass-through', v));
Promise.reject('r').then(undefined).catch((e) => log('reject pass-through', e));
Promise.resolve(4).then().then((v) => log('no args', v));
log('sync end');
