const log = (...a) => console.log(a.map((x) => typeof x === 'string' ? x : show(x)).join(' '));
function show(x) {
  if (x instanceof Error) return `${x.name}: ${x.message}`;
  if (typeof x === 'function') return `[function ${x.name}]`;
  if (x === undefined) return 'undefined';
  if (x instanceof Promise) return '[promise]';
  try { return JSON.stringify(x); } catch (e) { return String(x); }
}
const log2 = [];
Promise.resolve(1).finally(() => log2.push('f1')).then(() => log2.push('t1'));
Promise.resolve(2).then(() => log2.push('t2')).then(() => log2.push('t2b'));
Promise.resolve(3).then(() => log2.push('t3')).then(() => log2.push('t3b')).then(() => log2.push('t3c')).then(() => log('order', log2));
