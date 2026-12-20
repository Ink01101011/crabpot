'use strict'
const a = require('./a.js')
exports.seen = [a.before, a.after]
