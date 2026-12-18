interface Assumption {
  claim: string;
  source?: { path: string; lines?: [number, number] };
}

const copyOf = ({ source, ...rest }: Assumption): Assumption =>
  source ? { ...rest, source: { ...source } } : rest;

function sum([a, b]: [number, number]): number {
  return a + b;
}

export function probe(): string {
  const groups = new Map<string, number[]>([
    ["x", [1, 2]],
    ["y", [3]],
  ]);
  const rows = [...groups].map(([variant, g]) => `${variant}:${g.length}`);
  const a: Assumption = { claim: "c", source: { path: "p", lines: [1, 2] } };
  const b: Assumption = { claim: "d" };
  const ca = copyOf(a);
  return JSON.stringify([rows, ca, ca.source === a.source, copyOf(b), sum([2, 3])]);
}
