// A member assigned later reads undefined before its assignment (typeof, ===, ??, ||).
class Later {
  constructor() { this.before = [this.z === undefined, typeof this.z, this.z ?? 'd'] }
  set() { this.z = 0; return [this.z, this.z || 'falsy'] }
}
export function probe(): string {
  const o = new Later()
  return JSON.stringify([o.before, o.set(), Object.keys(o)])
}
