export function probe(): string {
  const out: string[] = [];
  for (const r of [undefined, 'plain']) {
    try { AbortSignal.abort(r).throwIfAborted(); out.push('none'); } catch (e: any) { out.push(typeof e); }
  }
  return out.join(' | ');
}
