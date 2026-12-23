export function probe(): string {
  const s: any = AbortSignal.abort();
  return [String(s), typeof s, s.onabort, Object.prototype.toString.call(s)].join(' | ');
}
