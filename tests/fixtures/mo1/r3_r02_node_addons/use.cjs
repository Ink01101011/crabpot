'use strict';
const r = require('pk');
module.exports = { r: typeof r === "object" ? r.v : r };
