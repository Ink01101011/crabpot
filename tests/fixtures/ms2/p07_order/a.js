'use strict'
const log = require('./log.js')
log.push('a:start')
const b = require('./b.js')
log.push('a:end')
module.exports = b
