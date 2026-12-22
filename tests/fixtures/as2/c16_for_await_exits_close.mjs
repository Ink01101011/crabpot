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
async function* gen(name) {
  try {
    yield name + 1;
    yield name + 2;
    yield name + 3;
  } finally {
    log(name, 'finally');
    await null;
    log(name, 'finally after await');
  }
}
async function byReturn() {
  for await (const v of gen('r')) {
    log('ret saw', v);
    return 'returned ' + v;
  }
}
async function byThrow() {
  try {
    for await (const v of gen('t')) {
      log('throw saw', v);
      throw new RangeError('body threw at ' + v);
    }
  } catch (e) {
    log('caught', e);
  }
}
async function byBreakNested() {
  outer: for (const k of [1, 2]) {
    for await (const v of gen('b' + k)) {
      log('nested saw', v);
      if (k === 1) continue outer;
      break outer;
    }
  }
  log('nested done');
}
byReturn().then((v) => log('byReturn', v));
byThrow().then(() => log('byThrow done'));
byBreakNested().then(() => log('byBreakNested done'));
Promise.resolve().then(() => log('t1')).then(() => log('t2')).then(() => log('t3')).then(() => log('t4')).then(() => log('t5')).then(() => log('t6')).then(() => log('t7')).then(() => log('t8'));
log('sync end');
