// JSON.stringify of an instance with an undefined, an arrow-valued and a null member.
class Rec {
  constructor() { this.u = undefined; this.f = () => 1; this.n = null; this.s = 'x' }
}
export function probe(): string {
  return JSON.stringify(new Rec())
}
