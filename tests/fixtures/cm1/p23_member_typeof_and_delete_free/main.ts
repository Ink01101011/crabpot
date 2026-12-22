// typeof of members of each kind, and a member holding an instance of another class.
class Inner { constructor() { this.k = 1 } }
class Outer {
  constructor() { this.i = new Inner(); this.a = [1, 2]; this.m = new Map(); this.b = true }
  kinds() { return [typeof this.i, typeof this.a, typeof this.m, typeof this.b, this.i.k, this.a.length, this.m.size] }
}
export function probe(): string {
  return JSON.stringify(new Outer().kinds())
}
