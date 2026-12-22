interface Ev { at: string; }
export function probe(): string {
  const evs: Ev[] = [{ at: '2025' }];
  const e: Ev | undefined = evs[0];
  return [e?.at, evs[0]?.at, evs.at(-1)?.at].join(',');
}
