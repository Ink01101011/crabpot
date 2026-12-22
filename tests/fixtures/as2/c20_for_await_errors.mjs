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
async function over(x, label) {
  try {
    for await (const v of x) log(label, 'v', v);
    log(label, 'ended');
  } catch (e) {
    log(label, 'caught', e);
  }
}
function make() {
  return 42;
}
async function overCall() {
  try {
    for await (const v of make()) log('never', v);
  } catch (e) {
    log('call caught', e);
  }
}
over(undefined, 'undef');
over(true, 'bool');
over({ a: 1 }, 'obj');
over([], 'empty');
overCall();
log('sync end');
