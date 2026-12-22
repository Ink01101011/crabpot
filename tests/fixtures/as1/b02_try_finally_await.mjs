const log = (...a) => console.log(a.map((x) => typeof x === 'string' ? x : show(x)).join(' '));
function show(x) {
  if (x instanceof Error) return `${x.name}: ${x.message}`;
  if (typeof x === 'function') return `[function ${x.name}]`;
  if (x === undefined) return 'undefined';
  if (x instanceof Promise) return '[promise]';
  try { return JSON.stringify(x); } catch (e) { return String(x); }
}
async function work(fail) {
  log('work start', fail);
  try {
    await null;
    log('in try', fail);
    if (fail) throw new Error('bad ' + fail);
    return 'ok';
  } catch (e) {
    log('caught', e);
    await null;
    return 'recovered';
  } finally {
    log('finally', fail);
  }
}
work(false).then((v) => log('a', v));
work(true).then((v) => log('b', v));
log('sync end');
