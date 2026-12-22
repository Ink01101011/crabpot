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
const visitor = {
  async Node(k) { log('Node', k); await null; return 'n' + k; },
  async Value(k) { return 'v' + k; },
  Collection: undefined,
};
async function visit(v, k) {
  const fn = v.Collection || v.Value || v.Node;
  const r = await fn(k);
  log('visited', k, r);
  return r;
}
const call = visitor.Node;
const pick = typeof visitor.Collection === 'function' ? visitor.Collection : visitor.Node;
log('types', typeof call, typeof pick, call === visitor.Node);
visit(visitor, 1).then((r) => log('then', r));
pick(2).then((r) => log('pick', r));
const holder = { fns: [visitor.Value, visitor.Node] };
Promise.all(holder.fns.map((f, i) => f(i))).then((xs) => log('all', xs));
const { Value } = visitor;
Value(9).then((x) => log('destructured', x));
log('sync end');
