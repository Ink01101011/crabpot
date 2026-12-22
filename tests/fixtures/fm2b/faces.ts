// J105-FM2b row 2: `name` and `length` of functions the compiler wrote, read through a value
// whose function it does not prove (a parameter), against Node.
function decl(a: number, b: number): number { return a + b; }
function typed(a: number, b?: string, c = 1, ...rest: number[]): number { return a + c + rest.length + (b ? 1 : 0); }
const expr = function (x: number) { return x; };
const named = function inner(x: number, y: number) { return x + y; };
const arrow = (u: number, v: number, w: number) => u + v + w;
const wrapped = ((x: number) => x) as (x: number) => number;
const obj = {
  a: function () { return 1; },
  b() { return 2; },
  c: (x: number) => x,
  'd e': function (p: number, q = 2) { return p + q; },
};
let late: (n: number) => number = (n) => n;
let maybe: ((n: number) => number) | undefined;

function nameOf(f: unknown): string { return (f as { name: string }).name; }
function lengthOf(f: unknown): number { return (f as { length: number }).length; }
function face(f: unknown): string { return JSON.stringify(nameOf(f)) + '/' + lengthOf(f); }
function pick(flag: boolean): unknown { return flag ? function () { return 0; } : (z: number) => z; }
function make(): unknown { return function (a: number, b: number) { return a * b; }; }
function withDefault(cb = function (k: number) { return k; }): unknown { return cb; }

export function probe(): string {
  late = function (n: number) { return n * 2; };
  maybe ??= (n: number, m: number) => n + m;
  function nested(a: number, { b }: { b: number }, [c]: number[]) { return a + b + c; }
  const inLocal = (s: string) => s;
  return [
    face(decl), face(typed), face(expr), face(named), face(arrow), face(wrapped),
    face(obj.a), face(obj.b), face(obj.c), face(obj['d e']),
    face(late), face(maybe), face(nested), face(inLocal),
    face(pick(true)), face(pick(false)), face(make()), face(withDefault()),
    face([function (x: number) { return x; }][0]), face([(x: number, y: number) => x][0]),
    [decl, expr, arrow].map((f) => (f as { name: string }).name).join('+'),
    decl(1, 2) + typed(1) + expr(1) + named(1, 2) + arrow(1, 2, 3) + wrapped(1),
  ].join(' ');
}
