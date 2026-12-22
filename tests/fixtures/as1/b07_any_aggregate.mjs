const log = (...a) => console.log(a.map((x) => typeof x === 'string' ? x : show(x)).join(' '));
function show(x) {
  if (x instanceof Error) return `${x.name}: ${x.message}`;
  if (typeof x === 'function') return `[function ${x.name}]`;
  if (x === undefined) return 'undefined';
  if (x instanceof Promise) return '[promise]';
  try { return JSON.stringify(x); } catch (e) { return String(x); }
}
Promise.any([Promise.reject(new Error('e1')), Promise.reject(new RangeError('e2'))]).catch((e) => {
  log('name', e.name, 'message', e.message, 'isAgg', e instanceof AggregateError, e instanceof Error);
  log('errors', e.errors.length, e.errors[0], e.errors[1]);
  log('String', String(e));
});
Promise.any([]).catch((e) => log('empty', e.name, e.errors.length, e.message));
Promise.any([Promise.reject(new Error('x')), Promise.resolve('y'), 'z']).then((v) => log('any value', v));
log('sync end');
