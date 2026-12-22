const log = (...a) => console.log(a.map((x) => typeof x === 'string' ? x : show(x)).join(' '));
function show(x) {
  if (x instanceof Error) return `${x.name}: ${x.message}`;
  if (typeof x === 'function') return `[function ${x.name}]`;
  if (x === undefined) return 'undefined';
  if (x instanceof Promise) return '[promise]';
  try { return JSON.stringify(x); } catch (e) { return String(x); }
}
async function fails(n) { await null; throw new RangeError('bad ' + n); }
async function caller() {
  try {
    await fails(1);
    log('not reached');
  } catch (e) {
    log('caught', e, e instanceof RangeError);
  }
  try {
    return await fails(2);
  } catch (e) {
    return 'recovered ' + e.message;
  } finally {
    log('caller finally');
  }
}
caller().then((v) => log('caller', v));
fails(3).catch((e) => log('direct', e));
log('sync end');
