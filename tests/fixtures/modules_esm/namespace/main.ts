// J105-MA1 (C02): `import * as ns`: members read as `ns.x` (a call, a constant, a class), and
// the namespace object read as a value (its keys in code-unit order, writes refused).
import * as lib from './lib.js';
import * as shapes from './shapes.ts';

function attempt(fn: () => unknown): string {
  try {
    fn();
    return 'ok';
  } catch (e) {
    return (e as Error).name + ': ' + (e as Error).message;
  }
}

export function probe(): string {
  const out: unknown[] = [];
  out.push(lib.add(lib.a, lib.b));
  out.push(new shapes.Square(3).area() + shapes.UNIT);
  out.push(Object.keys(shapes).join(','));
  out.push(JSON.stringify(shapes));
  out.push('UNIT' in shapes, typeof shapes);
  out.push(attempt(() => {
    (shapes as Record<string, unknown>)['UNIT'] = 5;
  }));
  out.push(attempt(() => {
    (shapes as Record<string, unknown>)['extra'] = 5;
  }));
  return JSON.stringify(out);
}
