class Item {
  static #seq = 100;
  readonly sku: string;
  tags: Set<string>;
  name: string; qty: number; price: number;
  constructor(name: string, qty: number, price: number, ...tags: string[]) {
    this.name = name; this.qty = qty; this.price = price;
    this.sku = `${name.slice(0, 3).toUpperCase()}-${Item.#seq++}`;
    this.tags = new Set(tags);
  }
  get value() { return this.qty * this.price; }
  clone(patch: Partial<Item> = {}) {
    const c = new Item(this.name, this.qty, this.price, ...this.tags);
    return Object.assign(c, patch);
  }
  [Symbol.toPrimitive](hint: string) { return hint === 'string' ? this.sku : this.value; }
}
class Inventory {
  #items = new Map<string, Item>();
  add(...items: Item[]) { for (const it of items) this.#items.set(it.sku, it); return this; }
  find(pred: (i: Item) => boolean) { return [...this.#items.values()].filter(pred); }
  take(sku: string, n: number): boolean {
    const it = this.#items.get(sku);
    if (!it || it.qty < n) return false;
    it.qty -= n;
    if (!it.qty) this.#items.delete(sku);
    return true;
  }
  get total() { let t = 0; this.#items.forEach((i) => (t += i.value)); return t; }
  get skus() { return Array.from(this.#items.keys()); }
  report() {
    const tags = new Set(this.find(() => true).flatMap((i) => [...i.tags]));
    return [...tags].sort().map((tag) => ({ tag, names: this.find((i) => i.tags.has(tag)).map((i) => i.name) }));
  }
}
export function probe() {
  const apple = new Item('apple', 10, 0.1, 'fruit', 'fresh');
  const nail = new Item('nail', 1000, 0.02, 'hardware');
  const kiwi = apple.clone({ name: 'kiwi', price: 0.7 });
  const inv = new Inventory().add(apple, nail, kiwi);
  kiwi.tags.add('import');
  const out: unknown[] = [inv.skus, inv.total, inv.report(), [...apple.tags]];
  out.push(`${apple}`, +apple, apple + 1, apple > kiwi, String(nail), [apple, kiwi].join(';'));
  out.push(inv.take(apple.sku, 3), apple.qty, inv.take(apple.sku, 100), inv.take(apple.sku, 7), inv.take(apple.sku, 1), inv.skus);
  const before = inv.find((i) => i.price < 1);
  inv.take(nail.sku, 1000);
  out.push(before.map((i) => `${i.name}:${i.qty}`), inv.total.toFixed(4));
  const sorted = before.toSorted((a, b) => a.value - b.value);
  out.push(sorted.map((i) => i.sku), before.map((i) => i.sku), Object.keys(apple), JSON.stringify(apple), apple);
  return JSON.stringify(out);
}
