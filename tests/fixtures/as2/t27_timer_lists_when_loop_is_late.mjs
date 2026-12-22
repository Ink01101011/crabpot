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
const busy = (ms) => { const s = Date.now(); while (Date.now() - s < ms) {} };
setTimeout(() => log('A: 1ms list, started at 0'), 1);
setTimeout(() => log('C: 5ms list, started at 0'), 5);
busy(9);
setTimeout(() => log('B: 1ms list, started at 9'), 1);
busy(5);
log('sync end at ~14ms');
