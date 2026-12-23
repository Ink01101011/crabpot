class C { }
export function probe() {
  const k = Symbol('k'), a = { [k]: 1 }, b = Object.freeze({ q: 1 }), c = Object.create({ z: 1 }), d = Object.create(null), e = { constructor: 5, [k]: 1 }, g = Object.defineProperty({}, 'h', { value: 1 });
  return [a.constructor === Object, b.constructor === Object, d.constructor, e.constructor, g.constructor === Object, typeof a.constructor, a.constructor.name, new C().constructor === C, C.prototype.constructor === C].join();
}
