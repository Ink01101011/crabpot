// J105-EV: every way a program reaches `eval` or `Function` as a value. Node's answer is recorded with
// --disallow-code-generation-from-strings.
const g: any = eval;
const F: any = Function;
const G: any = globalThis;
const o: any = { e: eval, F: Function };
function named() {
  return 1;
}
function* counted() {
  yield 1;
}
class K {
  static F: any = Function;
}
const log: string[] = [];
const text = (n: string): any => ({
  toString() {
    log.push(n);
    return n;
  },
});
const through = (f: any, make: boolean): any => (make ? new f('1') : f('1'));
const byDefault = (x: string, f: any = eval): any => f(x);

const forms: Array<[string, () => any]> = [
  ['indirect', () => (0, eval)('1')],
  ['const eval', () => g('1')],
  ['const Function', () => F('1')],
  ['new const', () => new F('')],
  ['globalThis.eval', () => globalThis.eval('1')],
  ['globalThis.Function', () => (globalThis as any).Function('1')],
  ['new globalThis.Function', () => new G.Function('1')],
  ['field', () => o.e('1')],
  ['new field', () => new o.F('1')],
  ['static', () => new K.F('1')],
  ['argument', () => through(Function, false)],
  ['new argument', () => through(Function, true)],
  ['default', () => byDefault('1')],
  ['literal constructor', () => (function () {}).constructor('1')],
  ['named constructor', () => (named as any).constructor('1')],
  ['class constructor', () => (K as any).constructor('1')],
  ['new constructor', () => new (named as any).constructor('1')],
  ['generator', () => (counted as any).constructor('1')],
  ['its prototype', () => (Object.getPrototypeOf(counted) as any).constructor('1')],
];

export function probe(): string {
  const out: string[] = [];
  for (const [name, form] of forms) {
    let n = 0;
    for (let i = 0; i < 2; i++) {
      try {
        form();
        n += 100;
      } catch (e: any) {
        n += e instanceof EvalError && e.message === 'Code generation from strings disallowed for this context' ? 1 : 10;
      }
    }
    out.push(name + ' ' + (n + 1));
  }
  for (const f of [() => F(text('a'), text('b')), () => new F(text('c')), () => g(text('d'))]) {
    try {
      f();
    } catch (e: any) {
      log.push(e.name);
    }
  }
  out.push(log.join());
  out.push([g === eval, F === Function, G.eval === g, G.Function === F, g === F].join());
  out.push([(named as any).constructor === F, (() => 1).constructor === Function, (counted as any).constructor === F, Object.getPrototypeOf(counted) === Function.prototype].join());
  out.push([typeof eval, typeof F, eval.name, F.name, F.length, F instanceof Function].join());
  out.push([(counted as any).constructor.name, named instanceof Function].join());
  return out.join('\n');
}
