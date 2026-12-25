// J105-EV3: probes of `capture_side_record`; the answers beside it are Node v26.13.0's.
class E1 extends Error { }
// ct-side
function p0(): string {
  const r: any[] = []; for (const e of [new Error('a'), new E1('b')] as any[]) { Object.defineProperty(e, '_z', { value: 1 }); Object.defineProperty(e, 'message', { get() { return 'M'; }, configurable: true, enumerable: true }); const q = Error.captureStackTrace(e, probe) as any; r.push(q === undefined, e.message + '!', Object.keys(e), 'stack' in e, Object.hasOwn(e, 'stack'), Object.prototype.propertyIsEnumerable.call(e, 'stack')); }
  return JSON.stringify(r);
}
export function probe(): string {
  return [
    'ct-side ' + p0(),
  ].join('\n');
}
