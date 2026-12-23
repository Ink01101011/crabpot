function bad(e) { return `${e.name}: ${e.message}`; }
function at(run) {
  try {
    const x = run();
    return x === undefined ? 'UNDEF' : x;
  } catch (e) {
    return bad(e);
  }
}
function e0() {
  return ['source' in /x/, 'flags' in /x/, 'lastIndex' in /x/, 'nope' in /x/];
}
function e1() {
  return 'a' in 5;
}
function e2() {
  return 'a' in 'abc';
}
function e3() {
  return 'a' in null;
}
function e4() {
  return 'a' in undefined;
}
function e5() {
  return 'a' in Symbol('q');
}
function e6() {
  return 'a' in 5n;
}
function e7() {
  return 'a' in true;
}
function e8() {
  return 'get' in new Map();
}
function e9() {
  return ['length' in [1], 'x' in [1], 'a' in { a: 1 }];
}
function e10() {
  const f = () => 1; return ['name' in f, 'zz' in f];
}
export function probe() {
  return JSON.stringify([
    at(e0),
    at(e1),
    at(e2),
    at(e3),
    at(e4),
    at(e5),
    at(e6),
    at(e7),
    at(e8),
    at(e9),
    at(e10),
  ]);
}
