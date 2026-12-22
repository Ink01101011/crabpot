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
let n = 0;
const iv = setInterval(function (a, b) {
  n++;
  log('tick', n, a, b, this === iv, this.hasRef());
  if (n === 2) clearInterval(this);
}, 2, 'A', 'B');
const iv2 = setInterval(() => log('never'), 50);
clearInterval(iv2);
setTimeout(() => {
  log('outer');
  Promise.resolve().then(() => { log('micro in timer'); setImmediate(() => log('imm from micro')); });
  queueMicrotask(() => log('qm in timer'));
  setTimeout(() => log('timeout from timer'), 0);
}, 20);
log('sync end', typeof iv, iv.hasRef());
