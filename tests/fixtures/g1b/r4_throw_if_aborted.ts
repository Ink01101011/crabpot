export function probe(): string {
  const s = AbortSignal.abort();
  let out = 'none';
  try { s.throwIfAborted(); } catch (e: any) { out = [e === s.reason, e.name, e.message].join(','); }
  const e2 = new TypeError('t');
  let out2 = 'none';
  try { AbortSignal.abort(e2).throwIfAborted(); } catch (e: any) { out2 = String(e === e2); }
  return out + ' | ' + out2;
}
