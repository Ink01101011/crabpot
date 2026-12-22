'use strict';
var g = require('./dep');
function shadow(g) { g = 1; return g; }
function reset() { g = 'reset'; }
exports.before = typeof g;
exports.s = shadow(5);
reset();
exports.after = g;
function read() { return g; }
exports.read = read;
