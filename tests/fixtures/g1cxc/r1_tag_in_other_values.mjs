export function probe() {
  const t = Symbol.toStringTag, vs = [new Date(0), /x/g, new Error('e'), new TypeError('t'), {}, [], () => 1, Object('s'), Object(1), Object(true)];
  const mine = Symbol('mine'), reg = Symbol.for('reg');
  const b = new ArrayBuffer(4);
  const ws = [b, new DataView(b), new Uint8Array(b), Promise.resolve(1), new Map(), new WeakSet(), new Date(1), Object('s')];
  return [vs.map(v => t in Object(v)).join(), ws.map(v => mine in v).join(), ws.map(v => reg in v).join(), ws.map(v => t in v).join(), Symbol.iterator in Object('s'), Symbol.iterator in Object(1), t in Object(5n)].join(' ');
}
