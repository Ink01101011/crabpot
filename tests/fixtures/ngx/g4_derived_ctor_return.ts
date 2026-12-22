// J105-NGX: a class that extends one whose constructor returns an object: `super()` would bind `this` to that
// object, which a Python constructor cannot give: stays outside the subset, loudly (J105-SY2X).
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
