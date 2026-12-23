export function probe(): string {
  const o = {
    items: [1, 2, 3],
    get count() { return this.items.length; },
    add(v: number) { this.items.push(v); return this.count; },
  };
  return JSON.stringify([o.add(9), o.count, o.items]);
}
