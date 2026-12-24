// J105-EV2: probes of `error_members`; the answers beside it are Node v26.13.0's.
const T = (f: () => any): any => { try { const v = f(); return v === undefined ? 'undefined' : v; } catch (e: any) { return 'E:' + e.name + ':' + e.message; } };
// err-absent
function p0(): string {
  const r: any[] = [];
  r.push((Error as any).foo === undefined, 'foo' in Error, (Error as any).bar?.x === undefined);
  return JSON.stringify(r);
}
// err-class-shadow
function p1(): string {
  const r: any[] = [];
  const g = () => { class Error { static captureStackTrace = 7; } return [Error.captureStackTrace, 'captureStackTrace' in Error]; }; r.push(g());
  return JSON.stringify(r);
}
// err-cst-dyn
function p2(): string {
  const r: any[] = [];
  const k = 'captureStack' + 'Trace'; const C: any = Error; r.push(typeof C[k], k in C);
  return JSON.stringify(r);
}
// err-cst-err
function p3(): string {
  const r: any[] = [];
  const e = new Error('m'); r.push(Error.captureStackTrace(e) === undefined, e.message, Object.keys(e), 'stack' in e);
  return JSON.stringify(r);
}
// err-cst-face
function p4(): string {
  const r: any[] = [];
  r.push((Error.captureStackTrace as any).name, Error.captureStackTrace.length, Error.captureStackTrace === Error.captureStackTrace, (TypeError as any).captureStackTrace === Error.captureStackTrace);
  return JSON.stringify(r);
}
// err-cst-if
function p5(): string {
  const r: any[] = [];
  if (Error.captureStackTrace) r.push('has'); if (typeof Error.captureStackTrace === 'function') r.push('fn');
  return JSON.stringify(r);
}
// err-cst-prim
function p6(): string {
  const r: any[] = [];
  r.push(T(() => Error.captureStackTrace(1 as any)), T(() => (Error as any).captureStackTrace()));
  return JSON.stringify(r);
}
// err-cst-set
function p7(): string {
  const r: any[] = [];
  const old = Error.captureStackTrace; (Error as any).captureStackTrace = 5; r.push((Error as any).captureStackTrace); Error.captureStackTrace = old; r.push(typeof Error.captureStackTrace);
  return JSON.stringify(r);
}
// err-cst-type
function p8(): string {
  const r: any[] = [];
  r.push(typeof Error.captureStackTrace, 'captureStackTrace' in Error, 'captureStackTrace' in TypeError);
  return JSON.stringify(r);
}
// err-cst-user
function p9(): string {
  const r: any[] = [];
  class M extends Error { constructor(m: string) { super(m); Error.captureStackTrace(this, M); this.name = 'M'; } } const e = new M('q'); r.push(String(e), e instanceof M, (M as any).captureStackTrace === Error.captureStackTrace);
  return JSON.stringify(r);
}
// err-cst-val
function p10(): string {
  const r: any[] = [];
  const c: any = 'captureStackTrace' in Error ? Error.captureStackTrace : () => {}; const e = new TypeError('m'); c(e, probe); r.push(String(e)); try { throw e; } catch (x: any) { r.push(x === e); }
  return JSON.stringify(r);
}
// err-iserror
function p11(): string {
  const r: any[] = [];
  r.push(typeof (Error as any).isError, 'isError' in Error, (Error as any).isError(new TypeError('a')), (Error as any).isError({}));
  return JSON.stringify(r);
}
// err-keys
function p12(): string {
  const r: any[] = [];
  r.push(Object.keys(Error), Object.keys(TypeError));
  return JSON.stringify(r);
}
// err-limit
function p13(): string {
  const r: any[] = [];
  r.push(Error.stackTraceLimit, 'stackTraceLimit' in Error);
  return JSON.stringify(r);
}
// err-limit-set
function p14(): string {
  const r: any[] = [];
  const o = Error.stackTraceLimit; Error.stackTraceLimit = 3; r.push(Error.stackTraceLimit + 1); Error.stackTraceLimit = o;
  return JSON.stringify(r);
}
// err-loop
function p15(): string {
  const r: any[] = [];
  let n = 0; for (const C of [Error, TypeError, RangeError]) { if (C.prototype === (Error.prototype as any)) n += 1; if ('captureStackTrace' in C) n += 10; } r.push(n);
  return JSON.stringify(r);
}
// err-proto-alias
function p16(): string {
  const r: any[] = [];
  const E = Error; r.push(E.prototype === Error.prototype, E.name);
  return JSON.stringify(r);
}
// err-proto-chain
function p17(): string {
  const r: any[] = [];
  r.push(Object.getPrototypeOf(Error.prototype) === Object.prototype, Error.prototype.constructor === Error, (Error.prototype as any) instanceof Error, typeof Error.prototype);
  return JSON.stringify(r);
}
// err-proto-dyn-name
function p18(): string {
  const r: any[] = [];
  r.push(Object.getPrototypeOf(new TypeError('a')).name);
  return JSON.stringify(r);
}
// err-proto-eq
function p19(): string {
  const r: any[] = [];
  r.push(Error.prototype === Object.getPrototypeOf(new Error('x')), TypeError.prototype === Object.getPrototypeOf(new TypeError('x')), Object.getPrototypeOf(TypeError.prototype) === Error.prototype);
  return JSON.stringify(r);
}
// err-proto-held
function p20(): string {
  const r: any[] = [];
  const p = Error.prototype; const m = new Map([[p, 1]]); r.push(m.get(Object.getPrototypeOf(new Error())), p === Error.prototype);
  return JSON.stringify(r);
}
// err-proto-keys
function p21(): string {
  const r: any[] = [];
  r.push(Object.keys(Error.prototype), 'name' in Error.prototype, 'message' in Error.prototype, 'zz' in Error.prototype);
  return JSON.stringify(r);
}
// err-proto-message
function p22(): string {
  const r: any[] = [];
  r.push(Error.prototype.message, TypeError.prototype.message);
  return JSON.stringify(r);
}
// err-proto-name
function p23(): string {
  const r: any[] = [];
  r.push(Error.prototype.name, RangeError.prototype.name);
  return JSON.stringify(r);
}
// err-proto-own
function p24(): string {
  const r: any[] = [];
  r.push(Object.getOwnPropertyNames(Error.prototype).sort(), Object.prototype.hasOwnProperty.call(Error.prototype, 'message'));
  return JSON.stringify(r);
}
// err-proto-set
function p25(): string {
  const r: any[] = [];
  const w = new WeakSet<object>([Object.prototype, Error.prototype]); r.push(w.has(Error.prototype), w.has(Object.getPrototypeOf(new Error('q'))), w.has(TypeError.prototype), w.has(new Error('z')));
  return JSON.stringify(r);
}
// err-proto-user
function p26(): string {
  const r: any[] = [];
  class M extends Error {} r.push(Object.getPrototypeOf(M.prototype) === Error.prototype);
  return JSON.stringify(r);
}
// err-shadow
function p27(): string {
  const r: any[] = [];
  const f = (Error: any) => [Error.prototype, Error.captureStackTrace, 'captureStackTrace' in Error]; r.push(f({ prototype: 1, captureStackTrace: 2 }));
  return JSON.stringify(r);
}
// err-sub-write
function p28(): string {
  const r: any[] = [];
  class M extends Error {} const S: any = M, E: any = Error; const old = E.captureStackTrace; S.captureStackTrace = 5; S.stackTraceLimit = 3; r.push(S.captureStackTrace, E.captureStackTrace === old, E.stackTraceLimit, Object.keys(S), Object.keys(E)); E.captureStackTrace = 6; r.push(E.captureStackTrace, Object.keys(E)); E.captureStackTrace = old;
  return JSON.stringify(r);
}
// err-user-proto
function p29(): string {
  const r: any[] = [];
  class M extends Error { x = 1; } const P: any = M.prototype; r.push(P.name, P.message, Object.hasOwn(P, 'name'), (M as any).captureStackTrace === (Error as any).captureStackTrace, new M('q').name, Object.getPrototypeOf(P) === Error.prototype);
  return JSON.stringify(r);
}
// err-write
function p30(): string {
  const r: any[] = [];
  const E: any = Error; const old = E.captureStackTrace; E.captureStackTrace = () => 7; r.push(E.captureStackTrace(), E.captureStackTrace === old); E.captureStackTrace = old; r.push(E.captureStackTrace === old); const s = E.stackTraceLimit; E.stackTraceLimit = 0; r.push(E.stackTraceLimit); E.stackTraceLimit = s; r.push(E.stackTraceLimit);
  return JSON.stringify(r);
}
export function probe(): string {
  return [
    'err-absent ' + p0(),
    'err-class-shadow ' + p1(),
    'err-cst-dyn ' + p2(),
    'err-cst-err ' + p3(),
    'err-cst-face ' + p4(),
    'err-cst-if ' + p5(),
    'err-cst-prim ' + p6(),
    'err-cst-set ' + p7(),
    'err-cst-type ' + p8(),
    'err-cst-user ' + p9(),
    'err-cst-val ' + p10(),
    'err-iserror ' + p11(),
    'err-keys ' + p12(),
    'err-limit ' + p13(),
    'err-limit-set ' + p14(),
    'err-loop ' + p15(),
    'err-proto-alias ' + p16(),
    'err-proto-chain ' + p17(),
    'err-proto-dyn-name ' + p18(),
    'err-proto-eq ' + p19(),
    'err-proto-held ' + p20(),
    'err-proto-keys ' + p21(),
    'err-proto-message ' + p22(),
    'err-proto-name ' + p23(),
    'err-proto-own ' + p24(),
    'err-proto-set ' + p25(),
    'err-proto-user ' + p26(),
    'err-shadow ' + p27(),
    'err-sub-write ' + p28(),
    'err-user-proto ' + p29(),
    'err-write ' + p30(),
  ].join('\n');
}
