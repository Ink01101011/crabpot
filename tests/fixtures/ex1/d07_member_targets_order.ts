// J105-EX1 row 3: member targets: a computed key, the receiver and the key evaluated before the
// read, a getter on the source read once per property, in source order.
class Src {
  reads: string[] = [];
  get x() {
    this.reads.push("x");
    return "X";
  }
  get y() {
    this.reads.push("y");
    return undefined;
  }
}
export function probe(): string {
  const log: string[] = [];
  const o: any = {};
  const arr: any[] = [0, 0];
  const obj = () => {
    log.push("obj");
    return o;
  };
  const key = (k: string) => {
    log.push("key:" + k);
    return k;
  };
  const s = new Src();
  ({ x: obj()[key("p")], y: arr[1] = "dflt" } = s as any);
  ({ [key("x")]: o.q } = s as any);
  return [JSON.stringify(o), arr.join("/"), log.join(">"), s.reads.join("")].join(" ");
}
