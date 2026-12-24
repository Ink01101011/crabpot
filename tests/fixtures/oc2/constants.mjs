const NAMES = ['E', 'LN2', 'LN10', 'LOG2E', 'LOG10E', 'PI', 'SQRT1_2', 'SQRT2'];
class Circle {
  constructor(r) { this.r = r; }
  area() { return Math.PI * this.r ** 2; }
  turn(degrees) { return (degrees * Math.PI) / 180; }
}
export function probe() {
  const all = [Math.E, Math.LN2, Math.LN10, Math.LOG2E, Math.LOG10E, Math.PI, Math.SQRT1_2, Math.SQRT2];
  const out = all.map((v, i) => `${NAMES[i]}=${v}`);
  for (const r of [1, 2, 0.5]) out.push(new Circle(r).area(), new Circle(r).turn(90 * r));
  out.push(Math.PI > 3 ? 'big' : 'small', Math.floor(Math.PI), 2 * Math.PI === Math.PI + Math.PI);
  return JSON.stringify(out);
}
