// A `this.y = 1` inside a quoted string assigns nothing; one in a template literal's text makes
// `w` a member of the bag that is never assigned: its read is undefined and `in` is false, as JS.
class Text {
  constructor() { this.note = 'this.y = 1'; this.t = `this.w = 2` }
  probeW() { return [this.w === undefined, typeof this.w] }
}
export function probe(): string {
  const o = new Text()
  return JSON.stringify([o.probeW(), Object.keys(o), 'w' in o, 'y' in o])
}
