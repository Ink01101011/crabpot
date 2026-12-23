export function probe(): string {
  const s: any = AbortSignal.abort();
  const r: any = s.reason;
  return [s.aborted, typeof r, r.name, r.message, r.code, r instanceof Error].join(' | ');
}
