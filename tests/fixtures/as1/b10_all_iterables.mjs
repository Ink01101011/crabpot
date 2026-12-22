const log = (...a) => console.log(a.map((x) => typeof x === 'string' ? x : show(x)).join(' '));
function show(x) {
  if (x instanceof Error) return `${x.name}: ${x.message}`;
  if (typeof x === 'function') return `[function ${x.name}]`;
  if (x === undefined) return 'undefined';
  if (x instanceof Promise) return '[promise]';
  try { return JSON.stringify(x); } catch (e) { return String(x); }
}
Promise.all(new Set([1, Promise.resolve(2), 3])).then((v) => log('set', v));
Promise.all('ab').then((v) => log('string', v));
Promise.all([]).then((v) => log('empty', v));
Promise.all([1, Promise.reject(new Error('one bad')), 3]).catch((e) => log('all rejects', e));
Promise.all(new Map([[1, 'a'], [2, 'b']])).then((v) => log('map', v));
log('sync end');
