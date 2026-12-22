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
function* nums() {
  yield 1;
  yield Promise.reject(new Error('r2'));
  yield 3;
}
async function main() {
  try {
    for await (const v of nums()) log('v', v);
  } catch (e) {
    log('caught', e);
  }
  for await (const ch of 'hi') log('ch', ch);
  for await (const [k, v] of new Map([['a', Promise.resolve(1)]])) log('entry', k, v);
  for await (const x of new Set([Promise.resolve('s1'), 's2'])) log('set', x);
  try {
    for await (const v of [Promise.resolve('ok'), Promise.reject(new TypeError('second')), 'never']) log('arr', v);
  } catch (e) {
    log('caught', e);
  }
  const later = (ms, v) => new Promise((r) => setTimeout(() => r(v), ms));
  for await (const v of [later(30, 'a'), later(10, 'b'), 'c']) log('timed', v);
  return 'main done';
}
main().then((v) => log(v));
log('sync end');
