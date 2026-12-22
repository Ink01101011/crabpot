// J105-EX1 neighbours: an array pattern with a default given what does not iterate: V8's
// TypeError, worded by the value's kind.
export function probe(): string {
  const t = (f: () => void) => {
    try {
      f();
      return "ok";
    } catch (e: any) {
      return e.constructor.name + ": " + e.message;
    }
  };
  let a: any;
  const n: any = null;
  const five: any = 5;
  const o: any = {};
  const u: any = undefined;
  return [
    t(() => {
      [a = 1] = n;
    }),
    t(() => {
      [a = 1] = five;
    }),
    t(() => {
      [a = 1] = o;
    }),
    t(() => {
      [a = 1] = u;
    }),
    t(() => {
      [[a]] = [null] as any;
    }),
    t(() => {
      [{ a }] = [null] as any;
    }),
  ].join(" | ");
}
