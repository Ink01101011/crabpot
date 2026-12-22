function all(fs: Array<() => number>): number[] {
  const errors: unknown[] = [];
  const out: number[] = [];
  for (const f of fs) {
    try { out.push(f()); } catch (e) { errors.push(e); }
  }
  if (errors.length > 0) throw new AggregateError(errors, `${errors.length} failed`);
  return out;
}
export function probe(): string {
  const parts: string[] = [];
  try {
    all([() => 1, () => { throw new RangeError('r'); }, () => { throw new TypeError('t'); }]);
  } catch (e) {
    if (e instanceof AggregateError) {
      parts.push(e.name, e.message, String(e.errors.length), e.errors.map((x: Error) => x.name).join('+'), String(e instanceof Error));
    }
  }
  parts.push(String(all([() => 2, () => 3])));
  const ctor = AggregateError;
  const made = ctor(new Set(['x']));
  parts.push(String(made), JSON.stringify(made.errors), String(made.constructor === AggregateError));
  try { new AggregateError(undefined as any); } catch (e) { parts.push((e as Error).name + ':' + (e as Error).message); }
  return parts.join('|');
}
