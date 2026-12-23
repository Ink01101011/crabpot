// J105-G1C row 2: the methods' names, lengths and texts are V8's.
export function probe() {
  var P = Symbol.prototype;
  var get = Object.getOwnPropertyDescriptor(P, 'description').get;
  var prim = P[Symbol.toPrimitive];
  return JSON.stringify([P.toString.name, P.toString.length, P.valueOf.name, get.name, get.length, prim.name, prim.length,
    String(P.toString), typeof P.valueOf]);
}
