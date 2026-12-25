export class Map {
  items: [string, number][] = [];
  set(k: string, v: number) { this.items.push([k, v]); return this; }
  get(k: string) { return this.items.findLast(([key]) => key === k)?.[1]; }
  get size() { return this.items.length; }
}
export class Error {
  message: string;
  constructor(message: string) { this.message = 'mine:' + message; }
  toString() { return this.message; }
}
export class Date {
  static now() { return 7; }
  getTime() { return 3; }
}
