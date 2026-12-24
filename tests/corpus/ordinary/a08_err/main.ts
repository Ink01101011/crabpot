class AppError extends Error {
  code: number;
  constructor(message: string, code: number, options?: { cause?: unknown }) { super(message, options); this.code = code; this.name = this.constructor.name; }
}
class NotFound extends AppError { constructor(what: string, cause?: unknown) { super(`${what} not found`, 404, { cause }); } }
class Result<T> {
  ok: boolean; value?: T; error?: Error;
  private constructor(ok: boolean, value?: T, error?: Error) { this.ok = ok; this.value = value; this.error = error; }
  static of<T>(fn: () => T): Result<T> { try { return new Result<T>(true, fn()); } catch (e) { return new Result<T>(false, undefined, e as Error); } }
  map<U>(f: (v: T) => U): Result<U> { return this.ok ? Result.of(() => f(this.value!)) : (this as unknown as Result<U>); }
}
function chain(e: unknown): string[] { return e instanceof Error ? [`${e.name}:${e.message}`, ...chain(e.cause)] : e === undefined ? [] : [String(e)]; }
function nested(n: number, log: string[]): number {
  try {
    if (n === 0) throw new NotFound('leaf');
    return nested(n - 1, log);
  } catch (e) {
    if (n === 2) throw new AppError('level2', 500, { cause: e });
    throw e;
  } finally { log.push('f' + n); }
}
function tricky() { let x = 1; try { return x; } finally { x = 2; } }
function override() { for (let i = 0; i < 3; i++) { try { if (i < 2) continue; return 'at ' + i; } finally { if (i === 0) continue; } } return 'end'; }
export function probe() {
  const log: string[] = [];
  const r = Result.of(() => nested(4, log));
  const out: unknown[] = [r.ok, chain(r.error), log, (r.error as AppError).code, r.map((v) => v).ok];
  const data: Record<string, any> = { a: { b: 1 } };
  for (const f of [() => data.a.b, () => data.x.b, () => data.a.b(), () => data.a.c.d.e, () => null!.x, () => new Array(-1), () => (1).toFixed(200), () => 'x'.repeat(-1), () => JSON.parse('{'), () => BigInt(1.5), () => { throw 'str'; }, () => { throw { custom: true }; }, () => structuredClone(() => 1)]) {
    const res = Result.of(f as () => unknown);
    out.push(res.ok ? res.value : [res.error?.constructor?.name ?? typeof res.error, res.error?.message ?? res.error]);
  }
  const e = new NotFound('user', 'db down');
  out.push(String(e), e.toString(), Object.keys(e), JSON.stringify(e), e instanceof NotFound, e instanceof AppError, e instanceof Error, e.cause, 'stack' in e, tricky(), override());
  return JSON.stringify(out);
}
