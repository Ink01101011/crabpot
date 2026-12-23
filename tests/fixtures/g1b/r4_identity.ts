export function probe(): string {
  const s = AbortSignal.abort();
  return [s.reason === s.reason, AbortSignal.abort().reason === AbortSignal.abort().reason, AbortSignal.abort() === AbortSignal.abort()].join(' | ');
}
