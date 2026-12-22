// A `this.y = 1` inside a string makes `y` no member; one inside a template literal's text
// over-approximates: its read is undefined, as JS reads a property never assigned.
class Text {
  constructor() { this.note = 'this.y = 1'; this.t = `this.w = 2` }
  w() { return this.w === undefined }
}
export function probe(): string {
  const o = new Text()
  return JSON.stringify([o.w(), Object.keys(o), 'w' in o])
}
