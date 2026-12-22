// A static method and an assigned member of the same name stays refused.
class Both {
  static make() { return 1 }
  constructor() { this.make = 2 }
  read() { return this.make }
}
export function probe(): string {
  return String(new Both().read())
}
