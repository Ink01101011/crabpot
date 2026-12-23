export function probe(): string {
  const e = new Error('boom');
  return [AbortSignal.abort('why').reason, AbortSignal.abort(null).reason, AbortSignal.abort(42).reason, AbortSignal.abort(e).reason === e, AbortSignal.abort(undefined).reason.name].join(' | ');
}
