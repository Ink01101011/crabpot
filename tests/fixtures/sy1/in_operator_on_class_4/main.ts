// `key in C` of a compiled class: static fields, accessors, methods (own and inherited), the
// function's own and prototype names, and instance-only or absent names.
class B extends Error { static f = 1; static get g(): number { return 2 } static m(): number { return 3 } i(): number { return 4 } }
class S extends B { static t = 0 }
export function probe(): string {
  const keys = ['f', 'g', 'm', 't', 'i', 'name', 'length', 'prototype', 'call', 'toString', 'hasOwnProperty', 'nope', 'message']
  return JSON.stringify([keys.map(k => k in B), keys.map(k => k in S)])
}
