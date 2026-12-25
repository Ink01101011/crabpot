// J105-EV: a binding of the program named `Function`, and a property named `eval`, are the program's own.
import { Function as Imported } from './own_function';

const one = (a: string): string => a + '1';

function parameter(Function: any): string {
  const F = Function;
  return Function('p') + F('q');
}
function local(): string {
  const Function = one;
  const F = Function;
  return Function('l') + F('m');
}
function classed(): any {
  class Function {
    a = 1;
  }
  const F: any = Function;
  return new Function().a + new F().a;
}
function globalParameter(globalThis: any): string {
  return globalThis.eval('g') + globalThis.Function('h');
}

export function probe(): string {
  const F: any = Imported;
  const own: any = { eval: one, constructor: one };
  let last = '';
  try {
    const real: any = Function;
    real('1');
  } catch (e: any) {
    last = e.name;
  }
  return [
    parameter(one),
    local(),
    classed(),
    globalParameter({ eval: one, Function: one }),
    F('i') + Imported('j'),
    own.eval('k') + own.constructor('n'),
    last,
  ].join('\n');
}
