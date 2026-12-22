'use strict';
var g = require('./dep');
var log = [typeof g];
if (g) {
  try { g(null, 'length'); } catch (e) { g = null; }
}
let n = require('./dep');
n = n('a', 'b') + '!';
module.exports = { g: g, log: log, n: n };
