const id = x => x;
class MA { static x = 1; static y = 'b'; static m() {} }
class MB extends MA { static w = 9; static x = 5 }
function cin_a() { class A { static x = 1; static y = 'b'; static m() {} #p = 1; z = 3 } const ks = c => { const r = []; for (const k in c) r.push(k); return r }; return ks(A) }
function cin_lit() { class A { static x = 1; static y = 'b'; static m() {} #p = 1; z = 3 } const r = []; for (const k in A) r.push(k); return r }
function cin_b() { class A { static x = 1; static y = 'b'; static m() {} #p = 1; z = 3 } class B extends A { static w = 9; static x = 5 } const ks = c => { const r = []; for (const k in c) r.push(k); return r }; return [ks(B), Object.keys(B)] }
function cin_blit() { class A { static x = 1; static y = 'b'; static m() {} #p = 1; z = 3 } class B extends A { static w = 9; static x = 5 } const r = []; for (const k in B) r.push(k, B[k]); return r }
function cin_all() { class A { static x = 1; static y = 'b'; static m() {} #p = 1; z = 3 } class B extends A { static w = 9; static x = 5 } const ks = c => { const r = []; for (const k in c) r.push(k); return r }; return [ks(A), Object.keys(A), Object.values(A), Object.entries(A), { ...A }] }
function cin_all2() { class A { static x = 1; static y = 'b'; static m() {} #p = 1; z = 3 } class B extends A { static w = 9; static x = 5 } const ks = c => { const r = []; for (const k in c) r.push(k); return r }; return [ks(B), Object.keys(B), Object.values(B), Object.entries(B), { ...B }] }
function cin_assign() { class A { static x = 1; static y = 'b'; static m() {} #p = 1; z = 3 } return Object.assign({}, A) }
function cin_assignb() { class A { static x = 1; static y = 'b'; static m() {} #p = 1; z = 3 } class B extends A { static w = 9; static x = 5 } return Object.assign({ q: 1 }, B) }
function cin_asg_getter() { class A { static get g() { return 1 } static x = 2 } return Object.assign({}, A) }
function cin_asg_onto() { class A { static x = 2 } class T { constructor() { this.x = 0 } } return Object.assign(new T(), A).x }
function cin_dyn() { class A { static x = 1; static y = 'b'; static m() {} #p = 1; z = 3 } return Object.assign({}, id(A), null, id(A)) }
function cin_entries() { class A { static x = 1; static y = 'b'; static m() {} #p = 1; z = 3 } return Object.entries(A) }
function cin_values() { class A { static x = 1; static y = 'b'; static m() {} #p = 1; z = 3 } return Object.values(A) }
function cin_spread() { class A { static x = 1; static y = 'b'; static m() {} #p = 1; z = 3 } return { q: 0, ...A } }
function cin_none() { class A { static m() {} }const ks = c => { const r = []; for (const k in c) r.push(k); return r }; return [ks(A), Object.keys(A), Object.entries(A), { ...A }, Object.assign({}, A)] }
function cin_late() { class A { static x = 1; static y = 'b'; static m() {} #p = 1; z = 3 } const ks = c => { const r = []; for (const k in c) r.push(k); return r }; A.q = 4; return [ks(A), Object.keys(A), { ...A }] }
function cin_acc() { class A { static get g() { return 1 } static x = 2 } const ks = c => { const r = []; for (const k in c) r.push(k); return r }; return [ks(A), Object.keys(A), { ...A }] }
function cin_name() { class A { static name = 'N'; static length = 4 } const ks = c => { const r = []; for (const k in c) r.push(k); return r }; return [ks(A), Object.keys(A)] }
function cin_shadow() { class A { static x = 1 } class B extends A { static x() {} } const ks = c => { const r = []; for (const k in c) r.push(k); return r }; return ks(B) }
function cin_block() { class A { static { this.s = 1 } static t = 2 } const ks = c => { const r = []; for (const k in c) r.push(k); return r }; return ks(A) }
function cin_expr() { const A = class { static x = 1; static y = 2 }; const r = []; for (const k in A) r.push(k); return r }
function cin_undef() { class A { static x; static y = undefined } const ks = c => { const r = []; for (const k in c) r.push(k); return r }; return [ks(A), Object.keys(A)] }
function cin_loop() { const out = []; for (let i = 0; i < 2; i++) { class A { static x = i } for (const k in A) out.push(k, A[k]) } return out }
function cin_inst() { class A { static x = 1; static y = 'b'; static m() {} #p = 1; z = 3 } const a = new A(); const r = []; for (const k in a) r.push(k); return r }
function cin_3() { class A { static a = 1 } class B extends A { static b = 1 } class C extends B { static c = 1 } const ks = c => { const r = []; for (const k in c) r.push(k); return r }; return [ks(C), Object.keys(C)] }
function cin_priv() { class A { static #p = 1; static _u = 2; static x = 3; static g() { return A.#p } } const ks = c => { const r = []; for (const k in c) r.push(k); return r }; return [ks(A), Object.keys(A), A.g()] }
function cin_mod() { const r = []; for (const k in MA) r.push(k); return [r, Object.keys(MA), { ...MA }] }
function cin_modb() { const r = []; for (const k in MB) r.push(k); return [r, Object.keys(MB), { ...MB }] }
function cin_modid() { const r = []; for (const k in id(MB)) r.push(k); return r }
function js(n, f) { try { const v = f(); return n + ' ' + (v === undefined ? 'undefined' : JSON.stringify(v)); } catch (e) { return n + ' THROW ' + e.name + ': ' + e.message; } }
export function probe() { return [js('cin_a', cin_a), js('cin_lit', cin_lit), js('cin_b', cin_b), js('cin_blit', cin_blit), js('cin_all', cin_all), js('cin_all2', cin_all2), js('cin_assign', cin_assign), js('cin_assignb', cin_assignb), js('cin_asg_getter', cin_asg_getter), js('cin_asg_onto', cin_asg_onto), js('cin_dyn', cin_dyn), js('cin_entries', cin_entries), js('cin_values', cin_values), js('cin_spread', cin_spread), js('cin_none', cin_none), js('cin_late', cin_late), js('cin_acc', cin_acc), js('cin_name', cin_name), js('cin_shadow', cin_shadow), js('cin_block', cin_block), js('cin_expr', cin_expr), js('cin_undef', cin_undef), js('cin_loop', cin_loop), js('cin_inst', cin_inst), js('cin_3', cin_3), js('cin_priv', cin_priv), js('cin_mod', cin_mod), js('cin_modb', cin_modb), js('cin_modid', cin_modid)].join('\n'); }
