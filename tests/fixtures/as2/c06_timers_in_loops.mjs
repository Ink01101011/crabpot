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
for (const i of [0, 1, 2]) {
  setTimeout(() => log('let', i), 3 - i);
}
const out = [];
for (const name of ['x', 'y']) {
  setTimeout(() => out.push(name), 1);
  setImmediate(() => out.push('imm ' + name));
}
setTimeout(() => log('out', out), 10);
let k = 0;
while (k < 2) {
  const at = k;
  queueMicrotask(() => log('qm', at));
  k++;
}
log('sync end');
