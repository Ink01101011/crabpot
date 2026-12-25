var lib = require('./lib.cjs');
var whole = require('./whole.cjs');
function getNative(o, k) { return o[k]; }
var dp = getNative(Object, 'defineProperty');
function hide(p) { dp(p, 'h', { value: 1, enumerable: false }); return [Object.keys(p), p.h]; }
exports.probe = function () { return JSON.stringify([hide(lib.t), hide(lib.u), hide(lib.v), hide(whole.w), hide(whole)]); };
