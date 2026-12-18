interface Ev {
  at: string;
  map: number;
  type: string;
}

function stamps(events: Ev[]): unknown[] {
  const out: unknown[] = [];
  for (const ev of events) {
    out.push(ev.at, ev.map);
  }
  return out;
}

export function probe(): string {
  const events: Ev[] = [
    { at: "2026-12-18T00:00:00Z", map: 1, type: "a" },
    { at: "2026-12-19T00:00:00Z", map: 2, type: "b" },
  ];
  const p = { at: "x" };
  return JSON.stringify([stamps(events), p.at]);
}
