// J105-EV2: the prototype object of a class of the program, of the runtime, and of one made while it runs.
class A {
  m(): number {
    return 1;
  }
}
class E extends Error {
  m(): number {
    return 1;
  }
}
class F extends E {}
class N {
  name = 'n';
  get message(): string {
    return 'g';
  }
}

function names(k: any): any[] {
  const p = k.prototype;
  return [
    typeof p,
    Object.getOwnPropertyNames(p).filter((n) => n !== 'toString'),
    Object.hasOwn(p, 'name'),
    Object.hasOwn(p, 'message'),
    p.constructor === k,
    'name' in p,
  ];
}

function made(): any {
  const D = class extends Error {};
  return D;
}

export function probe(): string {
  const D = made();
  const d: any = new D('dm');
  const r: any[] = [A, E, F, N, D, Error, TypeError, RangeError].map(names);
  r.push(Object.getPrototypeOf(F.prototype) === E.prototype, Object.getPrototypeOf(E.prototype) === Error.prototype);
  r.push(Object.getPrototypeOf(D.prototype) === Error.prototype, String(d), d.name, d instanceof D);
  const m: any = new Proxy(new Map(), {});
  const e: any = new Proxy(new E('p'), {});
  r.push(m instanceof Map, m instanceof A, m instanceof Error, e instanceof E, e instanceof Error, e instanceof Map);
  return JSON.stringify(r);
}
