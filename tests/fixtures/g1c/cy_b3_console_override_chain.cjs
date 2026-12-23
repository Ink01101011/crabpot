function T(f) { try { return JSON.stringify(f()); } catch (e) { return e.name + ': ' + e.message; } }
exports.probe = function () {
  var seen = [];
  var first = console.warn;
  console.warn = function (m) { seen.push("A" + m); first.call(console, "A-out"); };
  var second = console.warn;
  console.warn = function (m) { seen.push("B" + m); second.call(console, m); };
  console.warn("1");
  console.warn = first;
  console.warn("2");
  return JSON.stringify(seen);
};
