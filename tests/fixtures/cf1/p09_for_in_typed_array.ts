// J105-CF1: for-in over a typed array, whose keys crabpot does not reproduce: a loud stop.
export function probe(): string {
  const out: string[] = [];
  for (const k in new Uint8Array(2)) {
    out.push(k);
  }
  return JSON.stringify(out);
}
