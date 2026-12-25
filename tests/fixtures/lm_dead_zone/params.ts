// A parameter is in its dead zone until its own default has run.
const lines: string[] = [];
function say(name: string, f: () => any): void {
  let answer: string;
  try {
    answer = JSON.stringify(f());
  } catch (e: any) {
    answer = `${e.name}: ${e.message}`;
  }
  lines.push(`${name}: ${answer === undefined ? 'undefined' : answer}`);
}

const run = (f: any): any => f();
const calls: any[][] = [[], [undefined, 7], [1], [1, 2], [undefined, null]];
function each(name: string, f: any): void {
  for (const c of calls) say(`${name}(${JSON.stringify(c)})`, () => f(...c));
}

function later(a: any = b, b: any = 2): any { return [a, b]; }
each('later', later);
each('arrow', (a: any = b, b: any = 2) => [a, b]);
each('expression', function (a: any = [b], b: any = 2) { return [a, b]; });
each('itself', (a: any = a, b?: any) => [a, b]);
each('no default', (a: any = 1 + b, b?: any) => [a, b]);
each('before it', (a: any = 1, b: any = a) => [a, b]);
each('type', (a: any = typeof b, b: any = 2) => [a, b]);
each('element', (a: any = 1, [c = b, d = c]: any = [], b: any = 2) => [a, b, c, d]);
class C {
  z: any;
  constructor(a: any = b, b: any = 2) { this.z = [a, b]; }
  m(a: any = b, b: any = 2): any { return [a, b]; }
  static s(a: any = b, b: any = 2): any { return [a, b]; }
}
each('constructor', (...x: any[]) => new (C as any)(...x).z);
each('method', (...x: any[]) => (new C() as any).m(...x));
each('constructor', (...x: any[]) => new (C as any)(1, ...x).z);
each('method', (...x: any[]) => (new C(1) as any).m(...x));
each('static', (...x: any[]) => (C as any).s(...x));
function* gen(a: any = b, b: any = 2): any { yield a; yield b; }
each('generator', (...x: any[]) => [...(gen as any)(...x)]);
const rest0 = (a: any = r.length, ...r: any[]) => [a, r];
say('rest', () => rest0());
const rest1 = (a: any = run(() => r.length), ...r: any[]) => [a, r];
say('rest', () => rest1(undefined, 1));
const rest2 = (a: any = 0, ...r: any[]) => [a, r];
say('rest', () => rest2(undefined, 1));

// A function in a default: one that runs at once meets the dead zone, one that runs later does not.
each('early', (a: any = run(() => b), b: any = 2) => [a, b]);
each('early itself', (a: any = run(() => a), b: any = 2) => [a, b]);
each('early twice', (a: any = run(() => [b]), b: any = run(() => a), c: any = b) => [a, b, c]);
each('by name', (a: any = 1, b: any = 2, f: any = () => d, c: any = f(), d: any = 3) => [a, b, c, d]);
each('held', (a: any = () => b, b: any = 2) => [typeof a === 'function' ? a() : a, b]);
each('held in an object', (a: any = { f: () => b }, b: any = 2) => [a.f ? a.f() : a, b]);
each('write', (a: any = (b = 5), b: any = 2) => [a, b]);

export function probe(): string {
  return lines.join('\n');
}
