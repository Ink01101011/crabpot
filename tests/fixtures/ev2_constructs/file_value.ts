// J105-EV2: probes of `file_value`; the answers beside it are Node v26.13.0's.
const T = (f: () => any): any => { try { const v = f(); return v === undefined ? 'undefined' : v; } catch (e: any) { return 'E:' + e.name + ':' + e.message; } };
// file-callv
function p0(): string {
  const r: any[] = [];
  const F: any = File; r.push(T(() => F([], 'a')));
  return JSON.stringify(r);
}
// file-guard
function p1(): string {
  const r: any[] = [];
  const k = (d: any) => typeof File !== 'undefined' && d instanceof File ? 'file' : 'other'; r.push(k({}), k(3));
  return JSON.stringify(r);
}
// file-held
function p2(): string {
  const r: any[] = [];
  const m = new Map<any, string>([[File, 'f'], [Error, 'e']]); r.push(m.get(File), [Error, File].indexOf(File as any)); const o: any = { F: File }; r.push(({}) instanceof o.F, [1] instanceof o.F);
  return JSON.stringify(r);
}
// file-inst
function p3(): string {
  const r: any[] = [];
  const vs: any[] = [1, 'a', null, undefined, {}, [], new Map(), () => 1, new Error('x'), new Date(0), /a/, Symbol('q'), 5n, Object.create(null), File]; r.push(vs.map((v) => v instanceof File), vs.filter((v) => !(v instanceof File)).length);
  return JSON.stringify(r);
}
// file-local
function p4(): string {
  const r: any[] = [];
  const g = () => { class File { a = 1; } return new File() instanceof File && new File().a; }; r.push(g());
  return JSON.stringify(r);
}
// file-loop
function p5(): string {
  const r: any[] = [];
  let n = 0; for (const v of [1, {}, File]) if ((v as any) instanceof File) n++; else n += 10; r.push(n);
  return JSON.stringify(r);
}
// file-param
function p6(): string {
  const r: any[] = [];
  const f = (File: any, x: any) => [typeof File, x instanceof File]; class K {} r.push(f(K, new K()));
  return JSON.stringify(r);
}
// file-proxy
function p7(): string {
  const r: any[] = [];
  r.push(new Proxy({}, {}) instanceof File, new Proxy({}, { getPrototypeOf() { return Object.prototype; } }) instanceof File);
  return JSON.stringify(r);
}
// file-typeof
function p8(): string {
  const r: any[] = [];
  r.push(typeof File, typeof File !== 'undefined', typeof File === 'function');
  return JSON.stringify(r);
}
// file-value
function p9(): string {
  const r: any[] = [];
  const F: any = File; r.push(F === File, F.name, F.length, typeof F, F ? 1 : 2, ({}) instanceof F, T(() => F.prototype === File.prototype));
  return JSON.stringify(r);
}
export function probe(): string {
  return [
    'file-callv ' + p0(),
    'file-guard ' + p1(),
    'file-held ' + p2(),
    'file-inst ' + p3(),
    'file-local ' + p4(),
    'file-loop ' + p5(),
    'file-param ' + p6(),
    'file-proxy ' + p7(),
    'file-typeof ' + p8(),
    'file-value ' + p9(),
  ].join('\n');
}
