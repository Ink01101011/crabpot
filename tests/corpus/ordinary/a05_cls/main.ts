abstract class Vehicle {
  static count = 0;
  static kinds: string[] = [];
  static { this.kinds.push('base'); }
  protected km = 0;
  log: string[] = [];
  id: number;
  constructor() { this.id = ++Vehicle.count; this.init(); }
  init() { this.log.push('init base'); }
  abstract sound(): string;
  drive(d: number) { this.km += d; return this; }
  get odometer() { return this.km; }
  set odometer(v) { if (v < this.km) throw new RangeError('rollback'); this.km = v; }
  toString() { return `${this.constructor.name}:${this.id}:${this.odometer}:${this.sound()}`; }
}
class Car extends Vehicle {
  wheels = 4;
  static { Vehicle.kinds.push('car'); }
  sound() { return 'vroom'; }
  init() { this.log.push('init car wheels=' + this.wheels); }
}
class Truck extends Car {
  wheels = 18;
  load: number[] = [];
  sound() { return 'HONK ' + super.sound(); }
  drive(d: number) { super.drive(d * 2); this.load.push(d); return this; }
  get odometer() { return super.odometer + 0.5; }
  set odometer(v) { super.odometer = v; }
}
const Mix = <T extends new (...a: any[]) => object>(B: T) => class extends B { extra = 'mixed'; };
export function probe() {
  const fleet = [new Car(), new Truck(), new Car().drive(5), new Truck().drive(5)];
  const out: unknown[] = [fleet.map(String), fleet.map((v) => v.log), Vehicle.count, Vehicle.kinds, Car.count, Truck.kinds === Vehicle.kinds];
  fleet[1].odometer = 100;
  out.push(fleet[1].odometer, `${fleet[1]}`);
  try { fleet[1].odometer = 1; } catch (e) { out.push((e as Error).message); }
  fleet[2].odometer += 3;
  out.push(fleet[2].odometer, Object.keys(fleet[0]), fleet[0] instanceof Truck, fleet[1] instanceof Vehicle);
  const methods = ['sound', 'drive'] as const;
  out.push(methods.map((m) => m in fleet[0]), 'wheels' in fleet[1], Object.hasOwn(fleet[0], 'sound'), Car.prototype.constructor === Car, Object.getPrototypeOf(Truck) === Car, Car.name + Truck.length);
  return JSON.stringify(out);
}
