export function probe(): string {
  const r: any = AbortSignal.abort().reason;
  return [r instanceof TypeError, r instanceof RangeError, Object.hasOwn(r, 'message'), Object.hasOwn(r, 'name')].join(' | ');
}
