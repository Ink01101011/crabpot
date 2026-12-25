// J105-LM5e: the target of a compound or logical assignment is evaluated once, first, whatever the key, the getter or the
// right side rebinds. `order.node.txt`: Node v26.13.0's answer.
function key_reassigns_object_value(): string {
  const log: string[] = [];
  let o: any = { k: 1, b: 10 }; let q: any = { k: 100, b: 1000 }; const o1 = o; const q1 = q;
  const show = (): string => JSON.stringify([o1, q1]);
  const v = (o[(o = q, 'k')] += 1);
  return show() + v;
}
function key_call_reassigns_object(): string {
  const log: string[] = [];
  let o: any = { k: 1, b: 10 }; let q: any = { k: 100, b: 1000 }; const o1 = o; const q1 = q;
  const show = (): string => JSON.stringify([o1, q1]);
  const key = (): string => { o = q; return 'k'; };
  o[key()] += 1;
  return show();
}
function key_call_reassigns_object_value(): string {
  const log: string[] = [];
  let o: any = { k: 1, b: 10 }; let q: any = { k: 100, b: 1000 }; const o1 = o; const q1 = q;
  const show = (): string => JSON.stringify([o1, q1]);
  const key = (): string => { o = q; return 'k'; };
  const v = (o[key()] += 1);
  return show() + v;
}
function key_call_reassigns_object_logical(): string {
  const log: string[] = [];
  let o: any = { k: 1, b: 10 }; let q: any = { k: 100, b: 1000 }; const o1 = o; const q1 = q;
  const show = (): string => JSON.stringify([o1, q1]);
  const key = (): string => { o = q; return 'k'; };
  o[key()] &&= 7;
  return show();
}
function getter_reassigns_object(): string {
  const log: string[] = [];
  let o: any = { get k() { o = q; return 1; }, set k(v: any) { log.push('o' + v); } }; const q: any = { get k() { return 100; }, set k(v: any) { log.push('q' + v); } }; const o1 = o;
  o.k += 1; o = o1; const v = (o.k += 1); o = o1; o.k &&= 5; o = o1; const w = (o.k &&= 6); o = o1; let kk = 'k'; o[kk] -= 1; o = o1; o.k++;
  return log.join() + v + w;
}
function getter_reassigns_key(): string {
  const log: string[] = [];
  let k = 'a'; const o: any = { get a() { k = 'b'; return 1; }, set a(v: any) { log.push('a' + v); }, get b() { return 50; }, set b(v: any) { log.push('b' + v); } };
  o[k] += 1; k = 'a'; const v = (o[k] += 1); k = 'a'; o[k] &&= 5; k = 'a'; const w = (o[k] &&= 6); k = 'a'; o[k]++;
  return log.join() + v + w;
}
function getter_reassigns_both_value(): string {
  const log: string[] = [];
  let k = 'a'; let o: any; const q: any = { a: 70, b: 80 }; const o1: any = { get a() { o = q; k = 'b'; return 0; }, set a(v: any) { log.push('a' + v); }, b: 9 }; o = o1;
  o[k] ||= 1; o = o1; k = 'a'; const v = (o[k] ||= 2); o = o1; k = 'a'; o[k] ??= 3; log.push(k); return log.join() + v + JSON.stringify(q);
}
function param_and_loop_target(): string {
  const log: string[] = [];
  const f = (o: any, q: any): any[] => { const key = (): string => { o = q; return 'k'; }; const o1 = o; o[key()] *= 3; o = o1; const v = (o[key()] ||= 4); return [v, o1, q]; }; log.push(JSON.stringify(f({ k: 2 }, { k: 50 })));
  const os: any[] = [{ k: 1 }, { k: 2 }, { k: 3 }]; let cur: any = os[0]; const next = (): string => { cur = os[(os.indexOf(cur) + 1) % 3]; return 'k'; };
  for (let i = 0; i < 4; i++) { cur[next()] += 10; } for (let i = 0; i < 3; i++) { cur[next()] &&= 7 + i; } log.push(JSON.stringify(os));
  return log.join();
}
class N {
  tag: string; hook: any = null; log: string[]; constructor(t: string, l: string[]) { this.tag = t; this.log = l; }
  get #v(): any { if (this.hook) { this.hook(); } return this.tag === 'a' ? 1 : 100; } set #v(x: any) { this.log.push(this.tag + x); }
  static go(): string {
    const log: string[] = []; let a: any = new N('a', log); const a1 = a; const b: any = new N('b', log); a.hook = () => { a = b; };
    a.#v += 1; a = a1; a.#v &&= 7; return log.join();
  }
}
function private_getter_reassigns(): string { return N.go(); }
let mo: any = { k: 1, b: 10 }; let mq: any = { k: 100, b: 1000 }; const o1 = mo; const q1 = mq;
const key = (): string => { mo = mq; return 'k'; };
function go(): any[] { mo[key()] += 1; mo = o1; const v = (mo[key()] -= 3); mo = o1; mo[key()] &&= 7; mo = o1; const w = (mo[key()] &&= 8); mo = o1; return [v, w]; }
function module_let_target(): string { return JSON.stringify([go(), o1, q1]); }
function right_reassigns_object(): string {
  const log: string[] = [];
  let o: any = { k: 1, b: 10 }; let q: any = { k: 100, b: 1000 }; const o1 = o; const q1 = q;
  const show = (): string => JSON.stringify([o1, q1]);
  o.k += (o = q, 5); o = o1;
  const v = (o.k *= (o = q, 5)); o = o1;
  o['b'] -= (o = q, 5); o = o1; o.k &&= (o = q, 9); o = o1; const w = (o.b ||= 3, o.b &&= (o = q, 8));
  return show() + v + w;
}
function right_reassigns_key(): string {
  const log: string[] = [];
  let o: any = { k: 1, b: 10 }; let q: any = { k: 100, b: 1000 }; const o1 = o; const q1 = q;
  const show = (): string => JSON.stringify([o1, q1]);
  let k = 'k';
  o[k] += (k = 'b', 5); const a = k; k = 'k';
  const v = (o[k] *= (k = 'b', 5)); k = 'k'; o[k] &&= (k = 'b', 9); k = 'k'; const w = (o[k] &&= (k = 'b', 11));
  return show() + v + w + a;
}
function right_call_reassigns_name(): string {
  const log: string[] = [];
  let x: any = 2; let s = 'a'; let n = 7; const f = (): any => { x = 50; s = 'zz'; n = 90; return 1; };
  x += f(); log.push(String(x)); s += f(); log.push(s); n -= f(); log.push(String(n)); n = 7; n |= f(); log.push(String(n)); x = 0; x ||= f(); log.push(String(x));
  return log.join();
}
function computed_getset(): string {
  const log: string[] = [];
  const o: any = { _k: 6, get k() { log.push('get'); return this._k; }, set k(v: any) { log.push('set:' + String(v)); this._k = v; } };
  const r = (v: any): any => { log.push('r'); return v; };
  const key = (): any => { log.push('key'); return 'k'; };
  const ob = (): any => { log.push('ob'); return o; };
  o._k = 6; ob()[key()] += r(3);
  o._k = 6; log.push(String((ob()[key()] += r(3))));
  o._k = 6; ob()[key()] -= r(3);
  o._k = 6; log.push(String((ob()[key()] -= r(3))));
  o._k = 6; ob()[key()] *= r(3);
  o._k = 6; log.push(String((ob()[key()] *= r(3))));
  o._k = 6; ob()[key()] /= r(3);
  o._k = 6; log.push(String((ob()[key()] /= r(3))));
  o._k = 6; ob()[key()] %= r(3);
  o._k = 6; log.push(String((ob()[key()] %= r(3))));
  o._k = 6; ob()[key()] **= r(3);
  o._k = 6; log.push(String((ob()[key()] **= r(3))));
  o._k = 6; ob()[key()] &= r(3);
  o._k = 6; log.push(String((ob()[key()] &= r(3))));
  o._k = 6; ob()[key()] |= r(3);
  o._k = 6; log.push(String((ob()[key()] |= r(3))));
  o._k = 6; ob()[key()] ^= r(3);
  o._k = 6; log.push(String((ob()[key()] ^= r(3))));
  o._k = 6; ob()[key()] <<= r(3);
  o._k = 6; log.push(String((ob()[key()] <<= r(3))));
  o._k = 6; ob()[key()] >>= r(3);
  o._k = 6; log.push(String((ob()[key()] >>= r(3))));
  o._k = 6; ob()[key()] >>>= r(3);
  o._k = 6; log.push(String((ob()[key()] >>>= r(3))));
  o._k = 6; ob()[key()] ??= r(3);
  o._k = 6; log.push(String((ob()[key()] ??= r(3))));
  o._k = 6; ob()[key()] &&= r(3);
  o._k = 6; log.push(String((ob()[key()] &&= r(3))));
  o._k = 6; ob()[key()] ||= r(3);
  o._k = 6; log.push(String((ob()[key()] ||= r(3))));
  return log.join();
}
function null_object(): string {
  const log: string[] = [];
  const n: any = null; const k = (): any => { log.push('k'); return 'a'; }; const r = (): any => { log.push('r'); return 1; };
  try { n[k()] += r(); } catch (e) { log.push(String(e instanceof TypeError)); }
  try { n[k()] **= r(); } catch (e) { log.push(String(e instanceof TypeError)); }
  try { n[k()] ??= r(); } catch (e) { log.push(String(e instanceof TypeError)); }
  try { n[k()] &&= r(); } catch (e) { log.push(String(e instanceof TypeError)); }
  try { n[k()]++; } catch (e) { log.push(String(e instanceof TypeError)); }
  try { n.a += r(); } catch (e) { log.push(String(e instanceof TypeError)); }
  return log.join();
}
export function probe(): string {
  return [key_reassigns_object_value(), key_call_reassigns_object(), key_call_reassigns_object_value(), key_call_reassigns_object_logical(), getter_reassigns_object(), getter_reassigns_key(), getter_reassigns_both_value(), param_and_loop_target(), private_getter_reassigns(), module_let_target(), right_reassigns_object(), right_reassigns_key(), right_call_reassigns_name(), computed_getset(), null_object()].join('\n');
}
