// J105-FM2b row 3 (FM1 spec 5.5): a strict function's `arguments`, in the five forms, against
// Node. A module is strict: `arguments` does not alias the parameters.
function count() { return arguments.length; }
function second(a, b) { return String(arguments[1]); }
function pass() { return Math.max(...arguments); }
function list(a) { return Array.from(arguments).join('+'); }
function tail(first) { return Array.prototype.slice.call(arguments, 1).join('+'); }
function mid() { return Array.prototype.slice.call(arguments, 1, -1).join('+'); }
function copy() { return [0, ...arguments].join('+'); }
function strict(a) { a = 9; return String(arguments[0]) + '/' + a; }
function defaults(a, b = 5) { return arguments.length + ':' + b; }
function outer(x) {
  const inner = () => arguments[0] + arguments.length;
  return inner();
}
function callee() {
  try { return String(arguments.callee); } catch (e) { return e.constructor.name + ': ' + e.message; }
}
function edges() {
  return [arguments[-1], arguments[1.5], arguments[5], arguments['0'], arguments[1.0]].map(String).join(',');
}
const value = function (p, q) { return arguments.length + p; };
function rest(a, ...more) { return arguments.length + ':' + more.length; }

export function probe() {
  return [
    count(), count(1, 2, 3), second(1), second(1, 2, 3), pass(3, 9, 4), list(1, 2, 3),
    tail(1, 2, 3), mid(1, 2, 3, 4), copy(7, 8), strict(1), strict(), defaults(1), defaults(1, 2, 3),
    outer(10, 20), callee(), edges(1, 2), value(3, 4, 5), rest(1, 2, 3),
    [1, 2].map(count).join('/'),
  ].join(' ');
}
