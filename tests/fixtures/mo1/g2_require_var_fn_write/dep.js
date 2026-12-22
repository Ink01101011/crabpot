'use strict';
function f(o, k) { if (o === null) { throw new TypeError('no'); } return k; }
module.exports = f;
