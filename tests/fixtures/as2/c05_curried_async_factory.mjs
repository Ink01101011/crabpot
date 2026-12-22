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
class ParseError extends Error {}
const _parseAsync = (mkErr) => async (schema, value, params) => {
  const result = await schema(value);
  if (!result.ok) {
    const e = mkErr(params?.label ?? 'bad');
    throw e;
  }
  return result.value;
};
const parseAsync = _parseAsync((m) => new ParseError(m));
const schema = async (v) => (typeof v === 'number' ? { ok: true, value: v + 1 } : { ok: false });
parseAsync(schema, 1).then((v) => log('parsed', v));
parseAsync(schema, 'x', { label: 'not a number' }).catch((e) => log('error', e instanceof ParseError, e.message));
async function safe(fn, ...args) {
  try { return { ok: true, value: await fn(...args) }; } catch (e) { return { ok: false, message: e.message }; }
}
safe(parseAsync, schema, 'y').then((r) => log('safe', r));
safe(parseAsync, schema, 41).then((r) => log('safe', r));
log('sync end');
