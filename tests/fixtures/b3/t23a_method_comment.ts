// ADLC B3 (#27), R2.24: an object-literal method whose comments name `this`, `super`,
// `arguments` or `new.target` but whose code names none of them.
interface Rule {
  id: string;
  check(n: number, tag: string): string[];
}

function rulesFor(limit: number): Rule[] {
  const line: Rule = {
    id: "line",
    check(n, tag: string): string[] {
      // dormant by design: this match never fires above the limit
      if (n >= limit) return [];
      return [`${tag}:${n}<${limit}`];
    },
  };
  const block: Rule = {
    id: "block",
    /** JSDoc that says this, super and arguments. */
    check(n, tag: string): string[] {
      /* neither new.target nor this.n is read here */
      const out: string[] = [];
      for (let i = 0; i < n; i++) out.push(`${tag}${i}`); // super-simple: arguments unused
      return out;
    },
  };
  return [line, block];
}

export function probe(): string {
  const out: unknown[] = [];
  for (const r of rulesFor(3)) {
    out.push(r.id, r.check(1, "t"), r.check(5, "u"));
  }
  return JSON.stringify(out);
}
