class Node_ {
  children: Node_[] = [];
  parent?: Node_;
  name: string;
  constructor(name: string) { this.name = name; }
  add(...kids: Node_[]) { for (const k of kids) { k.parent = this; this.children.push(k); } return this; }
  get path(): string { return this.parent ? `${this.parent.path}/${this.name}` : this.name; }
  *walk(): Generator<Node_> { yield this; for (const c of this.children) for (const n of c.walk()) yield n; }
  find(name: string): Node_ | null {
    if (this.name === name) return this;
    for (const c of this.children) { const hit = c.find(name); if (hit) return hit; }
    return null;
  }
}
export function probe() {
  const root = new Node_('root');
  const src = new Node_('src').add(new Node_('a.ts'), new Node_('b.ts'));
  const lib = new Node_('lib').add(new Node_('c.ts'));
  root.add(src, lib);
  const out: unknown[] = [[...root.walk()].map((n) => n.path)];
  const moved = src.children.shift()!;
  lib.add(moved);
  out.push(moved.path, root.find('a.ts')?.path, root.find('zz'), src.children.map((c) => c.name));
  const rows: number[][] = Array(3).fill([]);
  rows[0].push(1);
  const fresh = Array.from({ length: 3 }, () => [] as number[]);
  fresh[0].push(1);
  out.push(rows, fresh);
  const grid = [...Array(3)].map((_, r) => Array.from('abc', (ch, c) => ch + r + c));
  const column = grid.map((row) => row[1]);
  grid[1][1] = 'X';
  out.push(grid, column, grid.flat().indexOf('X'));
  const xs = [1, 2, 3];
  for (const x of xs) if (xs.length < 7) xs.push(x * 10);
  let visited = 0;
  xs.forEach((x, i, self) => { visited++; if (i === 0) self.push(99); });
  out.push(xs, visited);
  const acc: (() => string)[] = [];
  for (const n of root.walk()) { const label = n.name; acc.push(() => label + '@' + n.path); }
  out.push(acc.map((f) => f()));
  for (const key in { b: 1, a: 2, 10: 3, 2: 4 }) out.push(key);
  return JSON.stringify(out, (k, v) => (k === 'parent' ? undefined : v));
}
