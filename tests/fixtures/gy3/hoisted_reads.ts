// J105-GY3: no function here reads the later binding its text spells: a key, a member, a binding of its own.
function arrow(): string {
  function open(){ return [1,2].map((settled) => settled + 1); } const o = open(); const settled = o.length; return JSON.stringify([o, settled]);
}
function arrowconst(): string {
  function open(){ return [1,2].map((x) => { const settled = x * 3; return settled + 1; }); } const o = open(); const settled = o.length; return JSON.stringify([o, settled]);
}
function catchp(): string {
  function open(){ try { throw new Error('q'); } catch (settled) { return (settled as Error).message; } } const o = open(); const settled = o + 1; return JSON.stringify([o, settled]);
}
function classdecl(): string {
  function mk(){ class Late { v = 1; } return new Late().v; } const o = mk(); class Late { v = 2; } return JSON.stringify([o, new Late().v]);
}
function comment(): string {
  function open(){ /* settled */ return 1; // settled
 } const o = open(); const settled = o * 2; return JSON.stringify([o, settled]);
}
function defpat(): string {
  function open({ q, settled = 3 }: any){ return settled + q; } const o = open({ q: 1 }); const settled = o * 2; return JSON.stringify([o, settled]);
}
function innerblock(): string {
  function open(){ let r = 0; { const settled = 2; r += settled; } for (const settled of [1,2]) r += settled; return r; } const o = open(); const settled = o * 2; return JSON.stringify([o, settled]);
}
function key(): string {
  function open(){ return { settled: 0, x: 1 }; } const o = open(); const settled = (n: number) => n + o.x; return JSON.stringify([o, settled(2)]);
}
function key2(): string {
  function open(){ return { x: 1, settled: 0 }; } const o = open(); const settled = (n: number) => n + o.x; return JSON.stringify([o, settled(2)]);
}
function let2(): string {
  function open(){ let settled = 1; const g = () => settled++; g(); return settled; } const o = open(); const settled = o * 2; return JSON.stringify([o, settled]);
}
function loopname(): string {
  const fs: Array<(x: {go: number}) => number> = []; for (const i of [1,2]) fs.push(function go(x: {go: number}) { return x.go + i; }); return JSON.stringify(fs.map((f) => f({go: 5})));
}
function member(): string {
  function open(x: {settled: number}){ return x.settled + 1; } const o = open({settled: 5}); const settled = o * 2; return JSON.stringify([o, settled]);
}
function method(): string {
  function open(){ class A { x: number; constructor(settled: number) { this.x = settled; } m(settled: number) { return settled + this.x; } static s() { const settled = 5; return settled; } } return new A(1).m(1) + A.s(); } const o = open(); const settled = o * 2; return JSON.stringify([o, settled]);
}
function namedarg(): string {
  function a(){ const {k} = {k: 2}; const [z = k] = []; return z; } const x = a(); const k = x + 1; return JSON.stringify([x, k]);
}
function nestedfn(): string {
  function a(){ function k(){ return 9; } return k(); } const x = a(); const k = x + 1; return JSON.stringify([x, k]);
}
function ometh(): string {
  function open(){ const a = { m(settled: number) { return settled; } }; return a.m(1); } const o = open(); const settled = o * 2; return JSON.stringify([o, settled]);
}
function ownconst(): string {
  function open(){ const settled = 4; return settled + 1; } const o = open(); const settled = (n: number) => n + o; return JSON.stringify([o, settled(2)]);
}
function param(): string {
  function open(settled: number){ return settled + 1; } const o = open(3); const settled = o * 2; return JSON.stringify([o, settled]);
}
function patparam(): string {
  function open({settled}: {settled: number}){ return settled + 1; } const o = open({settled: 3}); const settled = o * 2; return JSON.stringify([o, settled]);
}
function recur(): string {
  function outer(n: number): number { function open(): number { const settled = n - 1; return n <= 0 ? 0 : outer(settled); } const o = open(); const settled = o + n; return settled; } return JSON.stringify(outer(4));
}
function restp(): string {
  function open(q: number, z = (settled: number) => settled + q, ...settled: number[]){ return z(1) + settled.length; } const o = open(1, undefined, 5, 6); const settled = o * 2; return JSON.stringify([o, settled]);
}
function switchmember(): string {
  const f = (t: string, x: {kind: number}) => { switch (t) { case 'a': const kind = x.kind + 1; return kind; case 'b': return x.kind * 10; default: return { kind: 3 }.kind; } }; return JSON.stringify([f('a',{kind:1}), f('b',{kind:1}), f('c',{kind:1})]);
}
function swkey(): string {
  const f = (t: string): any => { switch (t) { case 'a': const kind = 3; return kind; case 'b': return { kind: 1 }; default: return [{ z: 1, kind: 2 }]; } }; return JSON.stringify([f('a'), f('b'), f('c')]);
}
function thru(): string {
  function b(){ return a(); } function a(){ const k = 3; return k; } const x = b(); const k = x + 1; return JSON.stringify([x, k]);
}
function usearrow(): string {
  const m = [1,2].map((get) => get * 2); const k = 5; function get(){ return k; } return JSON.stringify([m, get()]);
}
function usekey(): string {
  const m = { get: 1, a: 2 }; const k = 5; function get(){ return k; } return JSON.stringify([m, get()]);
}
function usemember(): string {
  const m = { get: 1 }; const o = m.get + 1; const k = 5; function get(){ return k; } return JSON.stringify([o, get()]);
}
function varin(): string {
  function a(){ var k = 3; return k; } const x = a(); const k = x + 1; return JSON.stringify([x, k]);
}
export function probe(): string {
  return [arrow(), arrowconst(), catchp(), classdecl(), comment(), defpat(), innerblock(), key(), key2(), let2(), loopname(), member(), method(), namedarg(), nestedfn(), ometh(), ownconst(), param(), patparam(), recur(), restp(), switchmember(), swkey(), thru(), usearrow(), usekey(), usemember(), varin()].join('\n');
}
