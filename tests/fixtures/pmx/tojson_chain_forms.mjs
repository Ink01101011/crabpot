function F(v) { this.v = v; }
Object.defineProperty(F.prototype, "toJSON", { get() { return () => "g" + this.v; } });
const nul = Object.create(null); nul.a = 1;
const side = Object.create({ toJSON() { return [this.k]; } }, { k: { value: 3, enumerable: true } });
export function probe() {
  return [
    JSON.stringify(new F(4)),
    JSON.stringify(nul),
    JSON.stringify(side),
    JSON.stringify({ x: Object.create({ toJSON: 5 }) }),
    JSON.stringify([Object.create({ toJSON(k) { return "k=" + k; } })], (k, v) => v),
  ].join("|");
}
