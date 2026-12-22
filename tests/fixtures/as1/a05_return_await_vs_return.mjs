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
async function inner() { return 1; }
async function retPlain() { return inner(); }
async function retAwait() { return await inner(); }
async function retValue() { return 1; }
retPlain().then(() => log('retPlain settled'));
retAwait().then(() => log('retAwait settled'));
retValue().then(() => log('retValue settled'));
Promise.resolve().then(() => log('t1')).then(() => log('t2')).then(() => log('t3')).then(() => log('t4')).then(() => log('t5'));
log('sync end');
