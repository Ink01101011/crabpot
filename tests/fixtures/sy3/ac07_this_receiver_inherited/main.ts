export function probe(): string {
  const base: any = { k: 'base', get who() { return this.k; } };
  const child: any = Object.create(base);
  child.k = 'child';
  return JSON.stringify([base.who, child.who, Object.keys(child)]);
}
