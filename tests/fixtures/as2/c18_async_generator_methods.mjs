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
async function* counter() {
  let n = 0;
  try {
    while (true) {
      const got = yield n;
      log('got', got);
      n += 1;
    }
  } catch (e) {
    log('gen caught', e);
    yield 'recovered';
  } finally {
    log('counter finally');
  }
}
const it = counter();
it.next('ignored').then((r) => log('r1', r));
it.next('a').then((r) => log('r2', r));
it.throw(new Error('boom')).then((r) => log('r3', r));
it.next('b').then((r) => log('r4', r), (e) => log('r4 rejected', e));
it.return('bye').then((r) => log('r5', r));
it.next().then((r) => log('r6', r));
const fresh = counter();
fresh.throw(new Error('early')).then(null, (e) => log('fresh rejected', e));
fresh.next().then((r) => log('fresh next', r));
log('typeof', typeof it, typeof it.next, Object.prototype.toString.call(it));
log('sync end');
