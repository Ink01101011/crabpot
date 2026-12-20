'use strict'
const { a, b: renamed, d } = require('./m.js')
module.exports = [a, renamed, typeof d]
