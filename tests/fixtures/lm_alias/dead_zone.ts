// Every site that means a builtin through a module-level `const` alias, run before the alias is bound and after.
const log: string[] = [];
const seen: string[] = [];
function note(v: any): any {
  seen.push('x');
  return v;
}
function say(name: string, f: () => any): void {
  try {
    log.push(`${name}: ${JSON.stringify(f())}`);
  } catch (e) {
    log.push(`${name}: ${(e as Error).name}: ${(e as Error).message}`);
  }
}
function args(): any {
  return P.slice.call(arguments).length;
}
class Holder {
  held: any = new M();
  test(v: any): any {
    return v instanceof M;
  }
}
const arrow = (v: any): any => v instanceof M;
function thrown(): any {
  throw new E('m');
}
function sites(): void {
  say('instanceof', () => new Map() instanceof M);
  say('instanceof reads its left side first', () => note(new Map()) instanceof M);
  say('not instanceof', () => !(({} as any) instanceof M));
  say('instanceof Error', () => (new TypeError('q') as any) instanceof E);
  say('instanceof in a class', () => new Holder().test(new Map()));
  say('instanceof in an arrow', () => arrow(new Map()));
  say('new', () => new M([[1, 2]]).get(1));
  say('new reads its callee first', () => new M(note([[1, 2]])).size);
  say('new of entries', () => new M(Object.entries({ a: 1 })).get('a'));
  say('new Error', () => new E('m').message);
  say('throw new', () => thrown());
  say('new Date', () => new D(0).toISOString());
  say('new RegExp', () => new R('a').test('a'));
  say('new Object', () => typeof new O());
  say('new Array', () => new A(3).length);
  say('new Array of two', () => new A(1, 2).join());
  say('new Array filled', () => new A(2).fill(0).join());
  say('Array', () => A(3).length);
  say('Array filled', () => A(2).fill(0).join());
  say('static call', () => N.isInteger(1));
  say('static call reads its object first', () => N.isInteger(note(1)));
  say('Object.keys', () => O.keys({ a: 1 }).join());
  say('Array.from', () => A.from('ab').length);
  say('Array.isArray', () => A.isArray([]));
  say('static value', () => typeof N.isInteger);
  say('static callback', () => [1].map(N.isInteger as any).join());
  say('constant', () => N.MAX_SAFE_INTEGER);
  say('prototype', () => Object.getPrototypeOf(new Map()) === M.prototype);
  say('call', () => S(5));
  say('callback', () => ['1'].map(N).join());
  say('typeof', () => typeof M);
  say('entries arrow', () => new Map(X({ a: 1 })).get('a'));
  say('Array.prototype method', () => P.slice.call([1, 2], 1).join());
  say('Array.prototype method read', () => typeof P.slice);
  say('Array.prototype of arguments', () => (args as any)(1, 2));
  say('Array.prototype by var', () => V.slice.call([1, 2], 1).join());
}
sites();
log.push(`operands: ${seen.join()}`);
const M = Map;
const E = Error;
const D = Date;
const R = RegExp;
const O = Object;
const A = Array;
const N = Number;
const S = String;
const X = (v: any) => Object.entries(v);
const P = Array.prototype;
var V = Array.prototype;
sites();

export function probe(): string {
  return log.join('\n');
}
