interface Extra {
  items?: string[];
}

class WorkflowError extends Error {
  readonly code: string;
  readonly fix: string;
  readonly items?: string[];

  constructor(code: string, message: string, fix: string, extra: Extra = {}) {
    if (!fix || fix.trim() === "") throw new TypeError("WorkflowError: fix must not be empty");
    const upper = code.toUpperCase();
    super(message);
    this.name = "WorkflowError";
    this.code = upper;
    this.fix = fix;
    if (extra.items) this.items = extra.items;
  }
}

export function probe(): string {
  const out: unknown[] = [];
  const e = new WorkflowError("bad-id", "id is bad", "pass a good id", { items: ["a"] });
  out.push(e instanceof WorkflowError, e instanceof Error, e.name, e.message, e.code, e.fix, e.items);
  try {
    new WorkflowError("x", "m", " ");
  } catch (err) {
    out.push(err instanceof TypeError, (err as Error).message);
  }
  return JSON.stringify(out);
}
