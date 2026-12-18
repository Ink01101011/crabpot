function workersOf(tag: string, log: string[]): string[] {
  log.push(tag);
  return [tag];
}

function pick(flags: boolean[], log: string[]): unknown[] {
  let workers: string[] | undefined;
  const out: unknown[] = [];
  for (const f of flags) {
    out.push(f && (workers ??= workersOf("w", log)).length);
  }
  return out;
}

export function probe(): string {
  const log: string[] = [];
  const groups = new Map<string, { n: number }>();
  for (const v of ["a", "b", "a"]) {
    let g = groups.get(v);
    if (!g) groups.set(v, (g = { n: 0 }));
    g.n += 1;
  }
  let x = 0;
  const y = (x = 5) + x;
  let z: string | null = null;
  const w = (z ||= "fallback") + (z &&= "both");
  return JSON.stringify([pick([false, true, true], log), log, [...groups], x, y, z, w]);
}
