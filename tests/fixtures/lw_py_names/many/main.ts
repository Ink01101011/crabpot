import $Z from './lib.ts';
const show = (f: () => any): void => { try { console.log(f()); } catch (e: any) { console.log(e.name, e.message); } };
const out: any[] = [];
function run() { for (let i = 0; i < 3; i++) { class $L { me() { return [$L.name, i]; } } out.push(new $L()); } }
run();
show(() => out.map((o) => o.me()));
show(() => out[0].constructor === out[1].constructor);
function mk(k: number) { class $K { v = k; me() { return [$K.name, this.v]; } } return $K; }
const a = mk(1);
const b = mk(2);
show(() => [a === b, new a().me(), new b().me(), a.name]);
function expr() { const $E = class { v = 5; }; const x‍y = class { v = 6; }; return [new $E(), $E.name, new x‍y().v]; }
show(() => expr());
function blocks() { const r: any[] = []; { class $B { v = 1; } r.push(new $B().v); } { class $B { v = 2; } r.push(new $B().v); } return r; }
show(() => blocks());
class $R { next: $R | null; constructor(d: number) { this.next = d > 0 ? new $R(d - 1) : null; } depth(): number { return this.next ? 1 + this.next.depth() : 0; } }
show(() => new $R(4).depth());
show(() => [new $Z().me(), $Z.name]);
