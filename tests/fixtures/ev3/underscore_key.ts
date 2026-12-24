// J105-EV3: probes of `underscore_key`; the answers beside it are Node v26.13.0's.
class A { x = 1; get(): any { const me: any = this; return me._z; } }
// us-assign
function p0(): string {
  const b: any = Object.assign(new A(), { _p: 1, q: 2 });
  return JSON.stringify([b, b._p + b.q, Object.keys(b)]);
}
// us-delete
function p1(): string {
  const b: any = new A(); Object.defineProperty(b, '_z', { value: 6, configurable: true }); const r1 = delete b._z; const r2 = [b._z === undefined, '_z' in b, Object.getOwnPropertyNames(b)];
  Object.defineProperty(b, '_z', { value: 7, configurable: true, enumerable: true }); let t = 'no'; const c: any = new A(); Object.defineProperty(c, '_z', { value: 1 }); try { delete c._z; } catch (e) { t = (e as Error).constructor.name + (e as Error).message; }
  return JSON.stringify([r1, r2, Object.keys(b), b._z, t]);
}
// us-delete-field
function p2(): string {
  const b: any = new A(); Object.defineProperty(b, '_z', { value: 6, configurable: true }); const r = [delete b.x, b.x === undefined, 'x' in b, delete b.nope, delete b.get, typeof b.get]; b.x = 5;
  return JSON.stringify([r, b, Object.getOwnPropertyNames(b), b.x + 1]);
}
// us-delete-internal
function p3(): string {
  const b: any = new A(); Object.defineProperty(b, '_z', { value: 6, configurable: true }); const r = []; for (const k of ['_js_side', '__dict__', '_js_frozen']) r.push(delete b[k]); Object.defineProperty(b, '_y', { value: 7 });
  return JSON.stringify([r, b._z + b._y, Object.getOwnPropertyNames(b)]);
}
// us-desc
function p4(): string {
  const a: any = new A(); Object.defineProperty(a, '_z', { value: 5 }); const b: any = new A(); Object.defineProperty(b, '_z', { value: 6, writable: true, enumerable: true, configurable: true });
  return JSON.stringify([Object.getOwnPropertyDescriptor(a, '_z'), Object.getOwnPropertyDescriptor(b, '_z'), Object.keys(a), Object.keys(b), b, Object.getOwnPropertyDescriptors(b)]);
}
// us-error
function p5(): string {
class E1 extends Error { }
  const e: any = new E1('m'); Object.defineProperty(e, '_z', { value: { def: [1] }, enumerable: false }); Object.defineProperty(e, '_y', { value: 2, enumerable: true, writable: true, configurable: true });
  Object.defineProperty(e, 'message', { get() { return 'M' + this._z.def.length; }, enumerable: true, configurable: true });
  return JSON.stringify([e.message, e, Object.keys(e), e._z.def, '_z' in e, e instanceof E1, String(e)]);
}
// us-freeze
function p6(): string {
  const b: any = new A(); Object.defineProperty(b, '_z', { value: 1, writable: true, enumerable: true, configurable: true }); Object.freeze(b); let t = ''; try { b._z = 5; } catch (e) { t = (e as Error).message; } let u = ''; try { b['_' + 'w'] = 5; } catch (e) { u = (e as Error).message; }
  return t + u + JSON.stringify([b._z, Object.isFrozen(b), Object.getOwnPropertyDescriptor(b, '_z')]);
}
// us-frozen-first
function p7(): string {
  const b: any = Object.freeze(new A()); let t = ''; try { Object.defineProperty(b, '_z', { value: 1 }); } catch (e) { t = (e as Error).constructor.name + (e as Error).message; } let u = ''; try { b['_' + 'w'] = 5; } catch (e) { u = (e as Error).message; }
  return t + u + JSON.stringify([b, '_z' in b]);
}
// us-getter
function p8(): string {
  const b: any = new A(); let n = 0; Object.defineProperty(b, '_z', { get() { n++; return this.x + 10; }, enumerable: true });
  const s = JSON.stringify([b._z, b.get(), b, { ...b }, Object.keys(b)]); let t = ''; try { b._z = 4; } catch (e) { t = (e as Error).message; }
  return s + n + t;
}
// us-hidden
function p9(): string {
  const a: any = new A(); Object.defineProperty(a, '_z', { value: 5, enumerable: false });
  return JSON.stringify([a._z + 1, a.get(), '_z' in a, Object.keys(a), Object.getOwnPropertyNames(a), a.hasOwnProperty('_z'), { ...a }, a, Object.entries(a).length]);
}
// us-inspect
function p10(): string {
  const b: any = new A(); Object.defineProperty(b, '_z', { value: 1, enumerable: true }); Object.defineProperty(b, '_h', { value: 1 });
  let s = ''; for (const [k, v] of Object.entries(b)) s += k + v; return s + String(b) + Object.prototype.propertyIsEnumerable.call(b, '_h');
}
// us-mix
function p11(): string {
function F(this: any, d: number) { this.d = d; }
F.prototype._p = 4;
  const e: any = new (F as any)(2); Object.defineProperty(e, '_z', { value: 2 }); e._w = 1; class Q { constructor(o: any) { Object.defineProperty(this, '_own', { value: o, configurable: true }); } get v(): any { const me: any = this; return me._own; } }
  const q: any = new Q(e); const pr: any = new Proxy(q, {}); return JSON.stringify([e, e._z + e._p, q, q.v._w, pr._own.d, '_own' in pr, Object.keys(pr), Reflect.ownKeys(q), Reflect.get(q, '_own') === e, Reflect.has(q, '_own')]);
}
// us-private
function p12(): string {
class P { #q = 3; x = 1; q(): number { return this.#q; } }
  const e: any = new P(); Object.defineProperty(e, '_q', { value: 2, enumerable: true }); Object.defineProperty(e, '#q', { value: 5, enumerable: true });
  return JSON.stringify([e.q(), e._q, e, e['#q']]);
}
// us-readonly
function p13(): string {
  const b: any = new A(); Object.defineProperty(b, '_z', { value: 4 }); let t = ''; try { b._z = 5; } catch (e) { t = (e as Error).constructor.name + ':' + (e as Error).message; } let u = ''; try { Object.defineProperty(b, '_z', { value: 9 }); } catch (e) { u = (e as Error).message; }
  return t + b._z + u;
}
// us-reserved-names
function p14(): string {
  const b: any = new A(); const r: any[] = []; for (const k of ['_jsx', '_JS_X', '_', '__x']) { Object.defineProperty(b, k, { value: 1, enumerable: true }); r.push(k, b[k]); } r.push(Object.keys(b)); return JSON.stringify(r);
}
// us-reserved-put
function p15(): string {
  const b: any = new A(); const r: any[] = []; for (const k of ['_jsx', '_JS_X', '_', '__x', '_x1']) { b[k] = k.length; r.push(b[k] + 1, k in b); } r.push(Object.keys(b)); return JSON.stringify(r);
}
// us-setter
function p16(): string {
  const b: any = new A(); let v = 0; Object.defineProperty(b, '_z', { get() { return v; }, set(q: number) { v = q * 2; } }); b._z = 4; b['_' + 'z'] += 1;
  return JSON.stringify([b._z, v, Object.keys(b)]);
}
// us-sub
function p17(): string {
class A { x = 1; }
class B extends A { _z = 2; m(): number { return this._z; } }
  const b = new B(); Object.defineProperty(b, '_z', { value: 9, enumerable: false }); const c = new B(); c._z += 1;
  return JSON.stringify([b.m() + 1, b, c.m(), c, Object.keys(b), Object.keys(c), '_z' in b]);
}
// us-two
function p18(): string {
  const r: string[] = []; for (let i = 0; i < 3; i++) { const b: any = new A(); if (i !== 1) Object.defineProperty(b, '_z', { value: i, enumerable: i === 2 }); r.push(JSON.stringify([b, '_z' in b, b._z === undefined])); } return r.join();
}
// us-write
function p19(): string {
  const b: any = new A(); const k = '_' + 'q'; b[k] = 3; b[k] += 1; b.y = 2;
  return JSON.stringify([b[k], b, Object.keys(b), k in b, Object.hasOwn(b, k), { ...b }, Object.values(b)]);
}
// us-write-dot
function p20(): string {
  const b: any = new A(); b._q = 3; b._q += 1; b.y = 2;
  return JSON.stringify([b._q, b, Object.keys(b), '_q' in b, Object.hasOwn(b, '_q'), { ...b }]);
}
// us-write-order
function p21(): string {
  const b: any = new A(); Object.defineProperty(b, '_z', { value: 1, writable: true, enumerable: true, configurable: true }); b.y = 2; b._z = 8; const r = []; for (const k in b) r.push(k);
  return JSON.stringify([b, r, Object.assign({}, b), structuredClone({ ...b })]);
}
export function probe(): string {
  return [
    'us-assign ' + p0(),
    'us-delete ' + p1(),
    'us-delete-field ' + p2(),
    'us-delete-internal ' + p3(),
    'us-desc ' + p4(),
    'us-error ' + p5(),
    'us-freeze ' + p6(),
    'us-frozen-first ' + p7(),
    'us-getter ' + p8(),
    'us-hidden ' + p9(),
    'us-inspect ' + p10(),
    'us-mix ' + p11(),
    'us-private ' + p12(),
    'us-readonly ' + p13(),
    'us-reserved-names ' + p14(),
    'us-reserved-put ' + p15(),
    'us-setter ' + p16(),
    'us-sub ' + p17(),
    'us-two ' + p18(),
    'us-write ' + p19(),
    'us-write-dot ' + p20(),
    'us-write-order ' + p21(),
  ].join('\n');
}
