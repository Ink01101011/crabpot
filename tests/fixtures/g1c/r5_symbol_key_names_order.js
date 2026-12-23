// J105-G1C row 5: events `eventNames()` (`Reflect.ownKeys(this._events)`): strings first in insertion order,
// then symbols in insertion order, and a delete in between.
function Emitter() { this._events = Object.create(null); }
Emitter.prototype.on = function (type, fn) { var events = this._events; events[type] = fn; return this; };
Emitter.prototype.off = function (type) { delete this._events[type]; return this; };
export function probe() {
  var a = Symbol('a'), b = Symbol('b');
  var e = new Emitter();
  e.on(b, 1).on('x', 2).on(a, 3).on('y', 4).off('x');
  return JSON.stringify(Reflect.ownKeys(e._events).map(function (k) { return typeof k === 'symbol' ? k.toString() : k; }));
}
