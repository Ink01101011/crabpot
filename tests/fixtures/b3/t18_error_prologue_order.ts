const log: string[] = [];
function note(s: string): number {
  log.push(s);
  return log.length;
}

class OrderError extends Error {
  code: number;
  tag = note("field");
  constructor(c: string, m: string) {
    const msg = `x: ${c}`;
    log.push("prologue");
    if (!m) throw new RangeError("no instance");
    super(msg);
    log.push("after super");
    this.code = this.tag;
  }
}

export function probe(): string {
  const out: unknown[] = [];
  const e = new OrderError("a", "m");
  out.push(e.message, e.code, Object.keys(e), e instanceof OrderError, e instanceof Error);
  try {
    new OrderError("b", "");
  } catch (err) {
    out.push((err as Error).name, (err as Error).message);
  }
  out.push(log);
  return JSON.stringify(out);
}
