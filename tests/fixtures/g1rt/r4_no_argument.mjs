class Own {
  add(a, b) {
    return ['own add', a === undefined, b === undefined];
  }
  at(a, b) {
    return ['own at', a === undefined, b === undefined];
  }
  charAt(a, b) {
    return ['own charAt', a === undefined, b === undefined];
  }
  charCodeAt(a, b) {
    return ['own charCodeAt', a === undefined, b === undefined];
  }
  codePointAt(a, b) {
    return ['own codePointAt', a === undefined, b === undefined];
  }
  concat(a, b) {
    return ['own concat', a === undefined, b === undefined];
  }
  delete(a, b) {
    return ['own delete', a === undefined, b === undefined];
  }
  endsWith(a, b) {
    return ['own endsWith', a === undefined, b === undefined];
  }
  every(a, b) {
    return ['own every', a === undefined, b === undefined];
  }
  exec(a, b) {
    return ['own exec', a === undefined, b === undefined];
  }
  fill(a, b) {
    return ['own fill', a === undefined, b === undefined];
  }
  filter(a, b) {
    return ['own filter', a === undefined, b === undefined];
  }
  find(a, b) {
    return ['own find', a === undefined, b === undefined];
  }
  findIndex(a, b) {
    return ['own findIndex', a === undefined, b === undefined];
  }
  findLast(a, b) {
    return ['own findLast', a === undefined, b === undefined];
  }
  flat(a, b) {
    return ['own flat', a === undefined, b === undefined];
  }
  flatMap(a, b) {
    return ['own flatMap', a === undefined, b === undefined];
  }
  forEach(a, b) {
    return ['own forEach', a === undefined, b === undefined];
  }
  get(a, b) {
    return ['own get', a === undefined, b === undefined];
  }
  getTime(a, b) {
    return ['own getTime', a === undefined, b === undefined];
  }
  has(a, b) {
    return ['own has', a === undefined, b === undefined];
  }
  includes(a, b) {
    return ['own includes', a === undefined, b === undefined];
  }
  indexOf(a, b) {
    return ['own indexOf', a === undefined, b === undefined];
  }
  join(a, b) {
    return ['own join', a === undefined, b === undefined];
  }
  lastIndexOf(a, b) {
    return ['own lastIndexOf', a === undefined, b === undefined];
  }
  localeCompare(a, b) {
    return ['own localeCompare', a === undefined, b === undefined];
  }
  map(a, b) {
    return ['own map', a === undefined, b === undefined];
  }
  match(a, b) {
    return ['own match', a === undefined, b === undefined];
  }
  matchAll(a, b) {
    return ['own matchAll', a === undefined, b === undefined];
  }
  normalize(a, b) {
    return ['own normalize', a === undefined, b === undefined];
  }
  padEnd(a, b) {
    return ['own padEnd', a === undefined, b === undefined];
  }
  padStart(a, b) {
    return ['own padStart', a === undefined, b === undefined];
  }
  push(a, b) {
    return ['own push', a === undefined, b === undefined];
  }
  reduce(a, b) {
    return ['own reduce', a === undefined, b === undefined];
  }
  repeat(a, b) {
    return ['own repeat', a === undefined, b === undefined];
  }
  replace(a, b) {
    return ['own replace', a === undefined, b === undefined];
  }
  replaceAll(a, b) {
    return ['own replaceAll', a === undefined, b === undefined];
  }
  search(a, b) {
    return ['own search', a === undefined, b === undefined];
  }
  set(a, b) {
    return ['own set', a === undefined, b === undefined];
  }
  slice(a, b) {
    return ['own slice', a === undefined, b === undefined];
  }
  some(a, b) {
    return ['own some', a === undefined, b === undefined];
  }
  sort(a, b) {
    return ['own sort', a === undefined, b === undefined];
  }
  splice(a, b) {
    return ['own splice', a === undefined, b === undefined];
  }
  split(a, b) {
    return ['own split', a === undefined, b === undefined];
  }
  startsWith(a, b) {
    return ['own startsWith', a === undefined, b === undefined];
  }
  substring(a, b) {
    return ['own substring', a === undefined, b === undefined];
  }
  test(a, b) {
    return ['own test', a === undefined, b === undefined];
  }
  toFixed(a, b) {
    return ['own toFixed', a === undefined, b === undefined];
  }
  toISOString(a, b) {
    return ['own toISOString', a === undefined, b === undefined];
  }
  toSorted(a, b) {
    return ['own toSorted', a === undefined, b === undefined];
  }
  toSpliced(a, b) {
    return ['own toSpliced', a === undefined, b === undefined];
  }
  toString(a, b) {
    return ['own toString', a === undefined, b === undefined];
  }
  trim(a, b) {
    return ['own trim', a === undefined, b === undefined];
  }
  unshift(a, b) {
    return ['own unshift', a === undefined, b === undefined];
  }
  with(a, b) {
    return ['own with', a === undefined, b === undefined];
  }
}
function v(x, r) { return [x === undefined ? 'U' : x === r ? 'SELF' : typeof x === 'object' && x !== null && !Array.isArray(x) ? [typeof x, x instanceof Map, x instanceof Set] : x, r instanceof Map || r instanceof Set ? [...r].map(String) : Array.isArray(r) ? r.map(String) : 0] }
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
  const r = new Map([[undefined, 'U'], ['a', 1]]); return [new Own().get(), v(at(() => r.get()), r)];
}
function e1() {
  const r = new Map([[undefined, 'U'], ['a', 1]]); return [new Own().has(), v(at(() => r.has()), r)];
}
function e2() {
  const r = new Map([[undefined, 'U'], ['a', 1]]); return [new Own().set(), v(at(() => r.set()), r)];
}
function e3() {
  const r = new Map([[undefined, 'U'], ['a', 1]]); return v(r.set(1), r);
}
function e4() {
  const r = new Map([[undefined, 'U'], ['a', 1]]); return [new Own().delete(), v(at(() => r.delete()), r)];
}
function e5() {
  const r = new Map([[undefined, 'U'], ['a', 1]]); return [new Own().forEach(), v(at(() => r.forEach()), r)];
}
function e6() {
  const r = new Set([undefined, 'a']); return [new Own().has(), v(at(() => r.has()), r)];
}
function e7() {
  const r = new Set([undefined, 'a']); return [new Own().add(), v(at(() => r.add()), r)];
}
function e8() {
  const r = new Set([undefined, 'a']); return [new Own().delete(), v(at(() => r.delete()), r)];
}
function e9() {
  const r = new Set([undefined, 'a']); return [new Own().forEach(), v(at(() => r.forEach()), r)];
}
function e10() {
  const r = new WeakMap(); return [new Own().get(), v(at(() => r.get()), r)];
}
function e11() {
  const r = new WeakMap(); return [new Own().has(), v(at(() => r.has()), r)];
}
function e12() {
  const r = new WeakMap(); return [new Own().set(), v(at(() => r.set()), r)];
}
function e13() {
  const r = new WeakMap(); return v(r.set(1), r);
}
function e14() {
  const r = new WeakMap(); return [new Own().delete(), v(at(() => r.delete()), r)];
}
function e15() {
  const r = new WeakSet(); return [new Own().has(), v(at(() => r.has()), r)];
}
function e16() {
  const r = new WeakSet(); return [new Own().add(), v(at(() => r.add()), r)];
}
function e17() {
  const r = new WeakSet(); return [new Own().delete(), v(at(() => r.delete()), r)];
}
function e18() {
  const r = [undefined, 'a', 3]; return [new Own().includes(), v(at(() => r.includes()), r)];
}
function e19() {
  const r = [undefined, 'a', 3]; return [new Own().indexOf(), v(at(() => r.indexOf()), r)];
}
function e20() {
  const r = [undefined, 'a', 3]; return [new Own().splice(), v(at(() => r.splice()), r)];
}
function e21() {
  const r = [undefined, 'a', 3]; return v(r.splice(1), r);
}
function e22() {
  const r = [undefined, 'a', 3]; return [new Own().map(), v(at(() => r.map()), r)];
}
function e23() {
  const r = [undefined, 'a', 3]; return [new Own().filter(), v(at(() => r.filter()), r)];
}
function e24() {
  const r = [undefined, 'a', 3]; return [new Own().find(), v(at(() => r.find()), r)];
}
function e25() {
  const r = [undefined, 'a', 3]; return [new Own().findIndex(), v(at(() => r.findIndex()), r)];
}
function e26() {
  const r = [undefined, 'a', 3]; return [new Own().some(), v(at(() => r.some()), r)];
}
function e27() {
  const r = [undefined, 'a', 3]; return [new Own().every(), v(at(() => r.every()), r)];
}
function e28() {
  const r = [undefined, 'a', 3]; return [new Own().reduce(), v(at(() => r.reduce()), r)];
}
function e29() {
  const r = [undefined, 'a', 3]; return v(r.fill(1), r);
}
function e30() {
  const r = [undefined, 'a', 3]; return [new Own().flatMap(), v(at(() => r.flatMap()), r)];
}
function e31() {
  const r = [undefined, 'a', 3]; return [new Own().forEach(), v(at(() => r.forEach()), r)];
}
function e32() {
  const r = 'undefined a'; return [new Own().includes(), v(at(() => r.includes()), r)];
}
function e33() {
  const r = 'undefined a'; return [new Own().indexOf(), v(at(() => r.indexOf()), r)];
}
function e34() {
  const r = 'undefined a'; return [new Own().lastIndexOf(), v(at(() => r.lastIndexOf()), r)];
}
function e35() {
  const r = 'undefined a'; return [new Own().startsWith(), v(at(() => r.startsWith()), r)];
}
function e36() {
  const r = 'undefined a'; return [new Own().endsWith(), v(at(() => r.endsWith()), r)];
}
function e37() {
  const r = 'undefined a'; return [new Own().split(), v(at(() => r.split()), r)];
}
function e38() {
  const r = 'undefined a'; return [new Own().replace(), v(at(() => r.replace()), r)];
}
function e39() {
  const r = 'undefined a'; return v(r.replace(1), r);
}
function e40() {
  const r = 'undefined a'; return [new Own().replaceAll(), v(at(() => r.replaceAll()), r)];
}
function e41() {
  const r = 'undefined a'; return v(r.replaceAll(1), r);
}
function e42() {
  const r = 'undefined a'; return [new Own().padStart(), v(at(() => r.padStart()), r)];
}
function e43() {
  const r = 'undefined a'; return v(r.padStart(1), r);
}
function e44() {
  const r = 'undefined a'; return [new Own().padEnd(), v(at(() => r.padEnd()), r)];
}
function e45() {
  const r = 'undefined a'; return [new Own().localeCompare(), v(at(() => r.localeCompare()), r)];
}
function e46() {
  const r = 'undefined a'; return [new Own().matchAll(), v(at(() => r.matchAll()), r)];
}
function e47() {
  const r = 'undefined a'; return [new Own().search(), v(at(() => r.search()), r)];
}
function e48() {
  const r = /undefined/; return [new Own().test(), v(at(() => r.test()), r)];
}
function e49() {
  const r = /undefined/; return [new Own().exec(), v(at(() => r.exec()), r)];
}
function e50() {
  const r = new Uint8Array([0, 3]); return v(r.fill(1), r);
}
function e51() {
  const r = new Uint8Array([0, 3]); return [new Own().set(), v(at(() => r.set()), r)];
}
function e52() {
  const r = new Uint8Array([0, 3]); return v(r.set(1), r);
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
    at(e11),
    at(e12),
    at(e13),
    at(e14),
    at(e15),
    at(e16),
    at(e17),
    at(e18),
    at(e19),
    at(e20),
    at(e21),
    at(e22),
    at(e23),
    at(e24),
    at(e25),
    at(e26),
    at(e27),
    at(e28),
    at(e29),
    at(e30),
    at(e31),
    at(e32),
    at(e33),
    at(e34),
    at(e35),
    at(e36),
    at(e37),
    at(e38),
    at(e39),
    at(e40),
    at(e41),
    at(e42),
    at(e43),
    at(e44),
    at(e45),
    at(e46),
    at(e47),
    at(e48),
    at(e49),
    at(e50),
    at(e51),
    at(e52),
  ]);
}
