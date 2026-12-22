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
const u = setTimeout(() => log('unref fires while the loop is alive'), 40);
u.unref();
log('hasRef', u.hasRef());
const back = setTimeout(() => log('ref again fires'), 50);
back.unref();
back.ref();
const t = setTimeout(() => log('by id never'), 50);
const id = +t;
log('id', typeof id, Number.isInteger(id), id > 0);
clearTimeout(String(id));
const im = setImmediate(() => log('cleared immediate never'));
clearImmediate(im);
const ims = [setImmediate(() => log('imm 1')), setImmediate(() => log('imm 2'))];
log('immediates', ims.length, typeof ims[0]);
setTimeout(() => log('refreshed fires'), 30).refresh();
log('sync end');
