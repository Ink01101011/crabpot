const log = (...a) => console.log(a.map((x) => typeof x === 'string' ? x : show(x)).join(' '));
function show(x) {
  if (x instanceof Error) return `${x.name}: ${x.message}`;
  if (typeof x === 'function') return `[function ${x.name}]`;
  if (x === undefined) return 'undefined';
  if (x instanceof Promise) return '[promise]';
  try { return JSON.stringify(x); } catch (e) { return String(x); }
}
Promise.resolve('v').then(null).then(undefined, null).then((v) => log('passed through', v));
Promise.reject(new Error('r')).then(5).catch((e) => log('reason through', e));
Promise.resolve('w').then('not a fn', 'also not').then((v) => log('strings ignored', v));
Promise.resolve(1).catch((e) => log('not called')).then((v) => log('catch skips', v));
log('sync end');
