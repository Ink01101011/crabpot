'use strict'
const log = require('./log.cjs')
log.push('c1')
const d = require('./d.js')
log.push('c2:' + d)
module.exports = 'c'
