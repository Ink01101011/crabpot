class Shape {
  static registry = new Map();
  static register() { Shape.registry.set(this.name.toLowerCase(), this); return this; }
  static create(kind, ...args) {
    const C = Shape.registry.get(kind);
    if (!C) throw new RangeError(`no shape ${kind}`);
    return new C(...args);
  }
  #id;
  static #count = 0;
  constructor() {
    if (new.target === Shape) throw new TypeError('abstract');
    this.#id = ++Shape.#count;
  }
  get id() { return this.#id; }
  area() { throw new Error('not implemented'); }
  describe() { return `${this.constructor.name}#${this.id} ${this.area().toFixed(2)}`; }
  valueOf() { return this.area(); }
  static isShape(x) { return #id in x; }
}
class Circle extends Shape {
  constructor(r = 1) { super(); this.r = r; }
  area() { return Math.PI * this.r ** 2; }
}
class Rect extends Shape {
  constructor(w, h) { super(); Object.assign(this, { w, h }); }
  area() { return this.w * this.h; }
  set side(v) { this.w = this.h = v; }
  get side() { return this.w === this.h ? this.w : NaN; }
}
class Square extends Rect {
  constructor(s) { super(s, s); }
  describe() { return 'sq ' + super.describe() + ` side=${this.side}`; }
}
[Circle, Rect, Square].forEach((c) => c.register());
export function probe() {
  const shapes = [['circle'], ['rect', 2, 3], ['square', 4], ['circle', 0.5], ['square', -1]].map(([k, ...a]) => Shape.create(k, ...a));
  const [first, ...others] = shapes;
  const out = [shapes.map((s) => s.describe()), Math.max(...shapes), first + 1, others[1] > others[0]];
  shapes.sort((a, b) => a - b);
  out.push(shapes.map((s) => s.id), first.id, others.map((s) => s.id));
  const sq = others[1];
  sq.side = 10;
  out.push(sq.area(), sq.side, shapes.at(-1) === sq, Object.keys(sq), { ...sq }, JSON.stringify(sq));
  out.push(shapes.filter((s) => s instanceof Rect).length, Shape.isShape(sq), Shape.isShape({}), [...Shape.registry.keys()]);
  for (const f of [() => new Shape(), () => Shape.create('hex'), () => Square(1)]) {
    try { f(); out.push('no'); } catch (e) { out.push(e.name + ': ' + e.message.slice(0, 20)); }
  }
  out.push(Object.getPrototypeOf(sq) === Square.prototype, sq.constructor.name, typeof Circle, Object.getOwnPropertyNames(Object.getPrototypeOf(sq)));
  return JSON.stringify(out);
}
