// J105-EX1 row 2: `this.x = v` as a value where `x` has only a getter: Node's strict TypeError.
class G {
  get x() {
    return 1;
  }
  run(): string {
    try {
      const r = ((this as any).x = 2);
      return "no:" + r;
    } catch (e: any) {
      return e.constructor.name + ": " + e.message;
    }
  }
}
export function probe(): string {
  return new G().run();
}
