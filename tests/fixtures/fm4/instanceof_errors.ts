class Mine extends Error {}
export function probe(): string {
  const es: unknown[] = [new EvalError('a'), new ReferenceError('b'), new URIError('c'), new Mine('d'), new TypeError('e'), new Date(0)];
  return es.map((e) => [e instanceof EvalError, e instanceof ReferenceError, e instanceof URIError, e instanceof Error,
    e instanceof Mine, e instanceof Object].map((b) => (b ? 1 : 0)).join('')).join(',');
}
