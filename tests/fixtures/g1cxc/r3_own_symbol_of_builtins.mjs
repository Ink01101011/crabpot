export function probe() {
  const h = Object.prototype.hasOwnProperty, k = Symbol('k'), t = Symbol.toStringTag, b = new ArrayBuffer(1);
  return [new Map(), new Set(), new WeakMap(), new WeakSet(), new Date(0), b, new DataView(b), new Uint8Array(b), Promise.resolve(), {}, [], 's', 1].map(v => h.call(v, k) + '/' + h.call(v, t)).join();
}
