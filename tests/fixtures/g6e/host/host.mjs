export class B extends Error { }
export class Bag { put(v) { this.later = v; this.mro = v; } }
export function make() { return new Bag(); }
