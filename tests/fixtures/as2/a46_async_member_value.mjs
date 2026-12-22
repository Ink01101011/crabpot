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
const visitor = { async Node(k) { log('Node', k); await null; return 'n' + k; }, Value: undefined };
const pick = visitor.Value || visitor.Node;
log('picked', typeof pick, pick === visitor.Node);
pick('k1').then((v) => log('answer', v));
const o = Object.assign({ Map: visitor.Node }, visitor);
o.Map('k2').then((v) => log('map answer', v));
log('sync end');
