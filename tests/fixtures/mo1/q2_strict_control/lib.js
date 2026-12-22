'use strict';
var fr = Object.freeze({ x: 1 });
var arr = Object.freeze([1, 2]);
var log = [];
function attempt(name, f) {
  try { log.push(name + '=' + String(f())); } catch (e) { log.push(name + '!' + e.name + ': ' + e.message); }
}
attempt('obj', () => { fr.x = 2; return fr.x; });
attempt('add', () => { fr.y = 3; return fr.y; });
attempt('key', () => { var k = 'x'; fr[k] = 9; return fr.x; });
attempt('arr', () => { arr[0] = 7; return arr[0]; });
attempt('push', () => { arr[2] = 7; return arr.length; });
attempt('str', () => { var s = 'abc'; s.foo = 1; s[0] = 'z'; return s + typeof s.foo; });
attempt('num', () => { var n = 5; n.p = 1; return n.p; });
attempt('map', () => { var m = new Map(); m.size = 3; return m.size; });
attempt('inc', () => { var r = fr.x++; return r + ',' + fr.x; });
attempt('pre', () => { return ++fr.x; });
attempt('idx', () => { var k = 'x'; return fr[k]++; });
attempt('cmp', () => { fr.x += 5; return fr.x; });
attempt('or', () => { fr.z ||= 4; return fr.z; });
attempt('val', () => { return (fr.x = 42); });
attempt('del', () => { return delete fr.x; });
attempt('delk', () => { var k = 'x'; return delete fr[k]; });
attempt('delnew', () => { return delete fr.nope; });
attempt('nul', () => { var u = null; u.x = 1; return 1; });
attempt('ok', () => { var o = {}; o.a = 1; o['b'] = 2; o.a++; return JSON.stringify(o); });
class K {
  get g() { return 1; }
  set2() { this.g = 2; return this.g; }
}
attempt('cls', () => { return new K().set2(); });
attempt('acc', () => { var k = new K(); k.g = 5; return k.g; });
module.exports = log;
