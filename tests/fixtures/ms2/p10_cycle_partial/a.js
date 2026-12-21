'use strict'
exports.before = 'a1'
const b = require('./b.js')
exports.after = 'a2'
exports.seen = b.seen
