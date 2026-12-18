interface M {
  briefContext?: (s: string, n: number) => string;
  escalate?: (s: string) => string[];
}

const calls: string[] = [];

function arg(tag: string): number {
  calls.push(tag);
  return 1;
}

function use(m: M | undefined, s: string): unknown[] {
  return [m?.briefContext?.(s, arg("a")), m?.escalate?.(s)?.length];
}

export function probe(): string {
  const full: M = { briefContext: (s, n) => `${s}:${n}`, escalate: (s) => [s, s] };
  const out: unknown[] = [use(full, "x"), use({}, "y"), use(undefined, "z"), calls.splice(0)];
  const f: ((n: number) => number) | undefined = undefined;
  const g: ((n: number) => number) | undefined = (n) => n + 1;
  out.push(f?.(arg("f")) ?? "none", g?.(arg("g")), calls.splice(0));
  return JSON.stringify(out);
}
