export function probe(): string {
  const s: any = AbortSignal.abort();
  return String(s.dispatchEvent);
}
