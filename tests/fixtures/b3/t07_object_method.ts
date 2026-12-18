interface Rule {
  id: string;
  check(n: number, tag: string): string[];
}

function rulesFor(limit: number): Rule[] {
  const low: Rule = {
    id: "low",
    check(n, tag: string): string[] {
      if (n >= limit) return [];
      return [`${tag}:${n}<${limit}`];
    },
  };
  return [low, { id: "any", check: (n, tag) => [`${tag}${n}`] }];
}

export function probe(): string {
  const out: unknown[] = [];
  for (const r of rulesFor(3)) {
    out.push(r.id, r.check(1, "t"), r.check(5, "u"));
  }
  return JSON.stringify(out);
}
