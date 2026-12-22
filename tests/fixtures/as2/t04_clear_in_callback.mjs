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
let t2;
const t1 = setTimeout(() => { log('t1 runs, clears t2'); clearTimeout(t2); }, 5);
t2 = setTimeout(() => log('t2 never'), 5);
const t3 = setTimeout(() => log('t3 never'), 1);
clearTimeout(t3);
clearTimeout(undefined); clearTimeout(null); clearTimeout(12345); clearTimeout('x');
log('sync end');
