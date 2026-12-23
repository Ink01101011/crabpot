exports.probe = function () {
  var orig = console.error, seen = [];
  console.error = function (m) { seen.push(m); if (seen.length < 3) orig.apply(console, arguments); };
  console.error('e1');
  var bound = console.error;
  console.error = orig;
  bound('e2');
  return JSON.stringify(seen);
};
