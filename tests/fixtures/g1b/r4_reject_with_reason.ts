export async function probe(): Promise<string> {
  const reason = AbortSignal.abort().reason;
  try { await Promise.reject(reason); return 'no'; } catch (e: any) { return [e === reason, e.name, e.message, e instanceof Error].join(','); }
}
