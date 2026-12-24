// J105-PF3: a method of a function's prototype, called on an instance of a class that extends the function, and what
// hides it: a field, a write, an own accessor, a getter or a static method of a class between.
class Bus { n = 1; send(x) { return this.n + x; } del(x) { return x; } }
function F() { this.k = 5; }
F.prototype.send = function (x) { return [this.k, x]; };
F.prototype.del = (x) => 'arrow' + x;
function D() { this.k = 6; }
D.prototype = Object.create(F.prototype);
D.prototype.del = function (a, b) { return [this.k, a, b]; };
class G extends F {}
class H extends D {}
class Hidden extends F { send = (x) => 'field' + x; }
class Static extends F { static send(x) { return 'static' + x; } }
class Get extends F { get send() { return () => 'got' + this.k; } }
const send = (o, x) => o.send(x);
const del = (o) => o.del(1);
const t = (f) => { try { return f(); } catch (e) { return e.name + ':' + e.message; } };
const out = [];
for (const C of [G, H, Hidden, Static, Bus]) { const o = new C(); out.push([send(o, 1), send(o, 2), del(o)]); }
const g = new G(), h = new G(), both = new G();
g.send = (x) => 'written' + x;
out.push([send(g, 1), send(h, 1), h.send(1, 2), h.send(), h.send(...[7, 8])]);
Object.defineProperty(both, 'send', { value: (x) => 'defined' + x, enumerable: false });
out.push(send(both, 4));
h.k = 9;
out.push(send(h, 4), new Get().send(), t(() => send(null)));
console.log(JSON.stringify(out));
