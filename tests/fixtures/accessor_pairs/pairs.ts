class Base {
  _w = 1;
  get w() {
    return this._w;
  }
  log(): string[] {
    return [];
  }
  set w(v: number) {
    this._w = v + 100;
  }
}

class A extends Base {
  _v = 1;
  #p = 2;
  static _s = 3;
  get x() {
    return this._v;
  }
  static get s() {
    return A._s;
  }
  get #q() {
    return this.#p;
  }
  get #ro() {
    return 7;
  }
  sum() {
    return this.x + this.#q + this.#ro;
  }
  static n() {
    return 5;
  }
  set x(v: number) {
    this._v = v;
  }
  set only(v: number) {
    this._v = v * 2;
  }
  set #q(v: number) {
    this.#p = v;
  }
  static set s(v: number) {
    A._s = v;
  }
  get last() {
    return 1;
  }
  set w(v: number) {
    this._w = v * 2;
  }
  run() {
    this.#q = 9;
    this.x += 1;
    const x = this.x;
    this.only = 4;
    return [x, this.x, this.#q, this.only === undefined, this.#ro];
  }
  get w() {
    return this._w;
  }
  writeRo() {
    try {
      (this as any).#ro = 1;
    } catch (e) {
      return String(e);
    }
    return '';
  }
}

export function probe() {
  const a = new A();
  const b = new A();
  A.s = 8;
  b.w = 5;
  const d = Object.getOwnPropertyDescriptor(A.prototype, 'x')!;
  return JSON.stringify([a.sum(), a.run(), b.sum(), a.w, b.w, A.s, A.n(), a.writeRo(), typeof d.get, typeof d.set]);
}
