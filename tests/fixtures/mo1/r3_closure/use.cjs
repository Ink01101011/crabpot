'use strict';
const a = require('alpha');
const b = require('beta/sub');
const bm = require('beta');
const c = require('gamma');
const d = require('delta');
const e = require('epsilon/feature/x');
const z = require('zeta/ToObject');
const l = require('./lib');
function run() {
  return [a, b, bm, c, d, e.tag, z.obj, l].join(",");
}
module.exports = { run: run };
