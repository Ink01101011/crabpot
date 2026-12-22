function f(module, exports) { return typeof module + "," + typeof exports; }
function g() { const require = (x) => x + "!"; return require("a") + typeof require; }
export function probe() { return f(1, "s") + "," + g(); }
