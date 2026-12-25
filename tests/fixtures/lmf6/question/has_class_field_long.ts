const log: any[] = [];
function n(x: any): any { log.push(String(x)); return x; }
function put(o: any, k: any, v: any): any { o[k] = v; return o; }
function own(m: any): any { return put({ a: 1 }, m, function (this: any, ...a: any[]) { log.push('own', this.a); return a.join('|') + '!'; }); }
function recv(m: any): any[] {
  const child: any = Object.create(own(m));
  const bare: any = Object.create(null); bare.a = 2;
  const def: any = {}; Object.defineProperty(def, m, { value: (x: any) => 'def' + x, enumerable: false });
  const acc: any = { get [m](): any { log.push('read'); return (x: any) => 'acc' + x; } };
  return [own(m), child, def, acc, { a: 1 }, null, undefined, new Set([1]), put({}, m, 5), put({}, m, null)];
}
function shown(r: any): any { return [typeof r, r == 5, r ? 1 : 0, typeof r === 'object' || typeof r === 'function' ? 'obj' : r + '!']; }
function t(f: any, o: any, m: any): any { log.length = 0; let r: any; try { r = shown(f(o)); } catch (e: any) { r = [e instanceof TypeError ? 'TypeError' : 'other']; } return [r, log.join(',')]; }
function f(v: any): any { class K { r: any = v.has(n(n(n(n(n(n(n(n(n(n(1)))))))))), n(n(n(n(n(n(n(n(n(n(2))))))))))); } return new K().r; }
export function probe(): string { return JSON.stringify(recv('has').map((o) => t(f, o, 'has'))); }
