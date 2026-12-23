export class Bag {
  items: string[] = [];
  static of(...xs: string[]): Bag { const b = new Bag(); b.items.push(...xs); return b; }
  in(x: string): boolean { return this.items.includes(x); }
  get is(): number { return this.items.length; }
}
