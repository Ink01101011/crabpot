'use strict'
const text = 'abc'
const { length } = text
const obj = { k: 'v' }
const { k, missing } = obj
module.exports = [length, k, typeof missing]
