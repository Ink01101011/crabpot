// J105-NGX: a class that extends one whose constructor returns an object: `super()` binds `this` to that
// object (J105-SY3: its fields are defined on it, and `new` answers it).
class Base {
  constructor(v: object | null) {
    if (v !== null) {
      return v;
    }
  }
}
class Derived extends Base {
  tag = "d";
}
export function probe(): void {
  console.log(new Derived(null).tag);
  console.log(new Derived({ x: 1 }).tag);
}
