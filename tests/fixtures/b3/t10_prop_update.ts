interface Metrics {
  rounds: number;
  hits: { caps: number; concurrency: number };
  label: string;
}

interface Frame {
  next: number;
  items: string[];
}

class Counter {
  m: Metrics;
  constructor() {
    this.m = { rounds: 0, hits: { caps: 0, concurrency: 0 }, label: "r" };
  }
  bump(by: number): void {
    this.m.hits.caps += by;
    this.m.rounds++;
    this.m.label += by;
  }
}

export function probe(): string {
  const metrics: Metrics = { rounds: 0, hits: { caps: 1, concurrency: 2 }, label: "x" };
  metrics.hits.caps += 3;
  metrics.hits.concurrency -= 1;
  metrics.hits.caps *= 2;
  metrics.rounds++;
  ++metrics.rounds;
  metrics.rounds--;
  const frame: Frame = { next: 0, items: ["p", "q", "r"] };
  const got: string[] = [];
  while (frame.next < frame.items.length) {
    got.push(frame.items[frame.next++]);
  }
  const before = frame.next--;
  const after = --frame.next;
  const s = { n: "5" as unknown as number };
  s.n++;
  const c = new Counter();
  c.bump(2);
  c.bump(3);
  return JSON.stringify([metrics, got, before, after, frame.next, s.n, c.m]);
}
