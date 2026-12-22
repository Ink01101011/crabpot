class A { tag = 'a'; get x() { return 'A:' + this.tag; } get y() { return 'Ay'; } m() { return 'Am'; } }
class B extends A { x2 = 'field'; get y() { return 'By>' + super.y; } }
class C extends B { tag = 'c'; r() { return [super.x, super.y, typeof super.m, super.m()].join(','); } }
export function probe() { return new C().r(); }
