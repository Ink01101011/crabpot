// A member named `_js_name` (an Object.prototype, Python or runtime name) stays refused.
class Odd {
  constructor() { this._js_name = 1 }
  read() { return this._js_name }
}
export function probe(): string {
  return String(new Odd().read())
}
