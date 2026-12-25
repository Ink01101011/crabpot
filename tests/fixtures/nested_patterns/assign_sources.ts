const t = (f: any) => { try { return JSON.stringify(f()); } catch (e: any) { return e.name + ': ' + e.message; } };
class B { x = 1; #p = 2; _u = 3; static s = 4; get g() { return this.#p; } m() { return 1; } } class D extends B { y: any = [1]; z?: number; c1 = 5; }
class E2 extends Error { code = 'E'; constructor(m: string) { super(m); this.name = 'E2'; } }
export function probe() {
  const n: any = null, u: any = undefined; const holes: any = [1, , 3]; const xs: any = [1, 2];
  const log: any[] = []; const tg: any = { set x(v: any) { log.push('x' + v); }, set y(v: any) { log.push('y' + v.length); } };
  Object.assign(tg, new D()); const same: any = new B(); 
  return JSON.stringify([t(() => Object.assign(n, {})), t(() => Object.assign(u)), t(() => Object.assign(...([] as any as [any]))), t(() => Object.assign(n, null)), Object.assign({}, new B()), Object.assign({ x: 0 }, new D(), { q: 1 }), Object.assign({}, new E2('m')), Object.assign({}, xs), Object.assign({}, holes), Object.assign({ 0: 'z' }, 'ab'), Object.assign({}, 5 as any, true, new Map([[1, 2]]), new Set([1]), () => 1), log, Object.assign(same, same) === same, Object.assign(new B(), { x: 9 }, new D()).x, Object.assign({}, B), Object.assign({}, new Date(0)), Object.assign({}, new Uint8Array([5, 6])), Object.assign({}, new Proxy({ k: 1 }, {})), Object.assign({}, new Proxy([1], {})), Object.assign({}, 'x1'.match(/(x)/))]);
}
