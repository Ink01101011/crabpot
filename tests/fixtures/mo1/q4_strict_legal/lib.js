var o = { static: 1, public: 2, with: 3, let: 4 };
let x = 0.5 + 0 + 0x1f + 0o7 + 0b1 + 1e3;
let a = 7;
let b = 8;
const s = '\0' + '\\1' + "\x41" + '\u0041';
class A { static m() { return o.static + o.with; } }
function f(p, q) { return p + q; }
var d1 = delete o.public;
var d2 = delete o['let'];
var d3 = delete (o.with);
try { f(1, 2); } catch (e) { x = 1; }
module.exports = [o.static, x, a, b, s, A.m(), f(1, 2), d1, d2, d3].join();
