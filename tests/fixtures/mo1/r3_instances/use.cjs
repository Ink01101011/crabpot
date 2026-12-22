'use strict';
const c = require('counter');
function again() { return c.hit(); }
function same(x) { return x === c; }
module.exports = { again: again, same: same };
