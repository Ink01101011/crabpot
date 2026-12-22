const log = (...a) => console.log(a.map((x) => typeof x === 'string' ? x : show(x)).join(' '));
function show(x) {
  if (x instanceof Error) return `${x.name}: ${x.message}`;
  if (typeof x === 'function') return `[function ${x.name}]`;
  if (x === undefined) return 'undefined';
  if (x instanceof Promise) return '[promise]';
  try { return JSON.stringify(x); } catch (e) { return String(x); }
}
const order = [];
const p1 = Promise.resolve().then(() => order.push('p1-1')).then(() => order.push('p1-2')).then(() => order.push('p1-3'));
const p2 = Promise.resolve().then(() => [order.push('p2-1'), Promise.resolve()][1]).then(() => order.push('p2-2'));
Promise.all([p1, p2]).then(() => log('order', order));
log('sync end');
