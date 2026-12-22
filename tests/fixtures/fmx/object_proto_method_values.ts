const has = Object.prototype.hasOwnProperty;
const pie = Object.prototype.propertyIsEnumerable;
class K { a = 1; m(): number { return 1; } }
function attempt(f: () => unknown): unknown { try { return f(); } catch (e) { const x = e as Error; return x.name + ':' + x.message; } }
export function probe(): string {
  const o: any = { a: 1, __proto__x: 2 };
  const xs: number[] = new Array(3); xs[0] = 1; xs[2] = 3;
  const k = new K();
  const e = new Error('m');
  const out: unknown[] = [
    typeof has, has === Object.prototype.hasOwnProperty, has.name, has.length, pie.name, pie.length, String(has),
    has.call(o, 'a'), has.call(o, 'b'), has.call(o, 'toString'), has.call(xs, 0), has.call(xs, 1), has.call(xs, 'length'),
    has.call('abc', 1), has.call('abc', 5), has.call(5, 'x'), has.call(k, 'a'), has.call(k, 'm'), has.call(e, 'message'), has.call(e, 'stack'),
    has.call(Object.prototype, 'toString'), has.call(Object.prototype, 'a'), has.apply(o, ['a']), has.call(o, { toString: () => 'a' }),
    attempt(() => has.call(null, 'a')), attempt(() => has.call(undefined, 'a')), attempt(() => (has as any)('a')),
    pie.call(o, 'a'), pie.call(o, 'z'), pie.call(xs, 0), pie.call(xs, 'length'), pie.call('abc', 0), pie.call('abc', 'length'),
    pie.call(k, 'a'), pie.call(e, 'message'), pie.call(Object.prototype, 'toString'), attempt(() => pie.call(null, 'a')),
    [{ a: 1 }, { b: 2 }].filter((x) => has.call(x, 'a')).length,
  ];
  return JSON.stringify(out);
}
