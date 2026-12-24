class TreeNode<T> {
  left?: TreeNode<T>; right?: TreeNode<T>; height = 1;
  value: T;
  constructor(value: T) { this.value = value; }
}
class AVL<T> {
  root: TreeNode<T> | undefined;
  size = 0;
  compare: (a: T, b: T) => number;
  constructor(compare: (a: T, b: T) => number = (a: any, b: any) => a - b) { this.compare = compare; }
  insert(...values: T[]) { for (const v of values) this.root = this.#insert(this.root, v); return this; }
  #h(n?: TreeNode<T>) { return n?.height ?? 0; }
  #fix(n: TreeNode<T>) { n.height = 1 + Math.max(this.#h(n.left), this.#h(n.right)); return n; }
  #rotate(n: TreeNode<T>, side: 'left' | 'right'): TreeNode<T> {
    const other = side === 'left' ? 'right' : 'left';
    const pivot = n[other]!;
    n[other] = pivot[side];
    pivot[side] = this.#fix(n);
    return this.#fix(pivot);
  }
  #insert(n: TreeNode<T> | undefined, v: T): TreeNode<T> {
    if (!n) { this.size++; return new TreeNode(v); }
    const c = this.compare(v, n.value);
    if (c === 0) return n;
    if (c < 0) n.left = this.#insert(n.left, v); else n.right = this.#insert(n.right, v);
    const balance = this.#h(n.left) - this.#h(n.right);
    if (balance > 1) {
      if (this.#h(n.left!.right) > this.#h(n.left!.left)) n.left = this.#rotate(n.left!, 'left');
      return this.#rotate(n, 'right');
    }
    if (balance < -1) {
      if (this.#h(n.right!.left) > this.#h(n.right!.right)) n.right = this.#rotate(n.right!, 'right');
      return this.#rotate(n, 'left');
    }
    return this.#fix(n);
  }
  *walk(n = this.root): IterableIterator<T> { if (!n) return; yield* this.walk(n.left!); yield n.value; yield* this.walk(n.right!); }
  get height() { return this.#h(this.root); }
  shape(n: TreeNode<T> | undefined): string { return n ? `(${this.shape(n.left)}${String(n.value)}${this.shape(n.right)})` : ''; }
}
export function probe() {
  const nums = new AVL<number>().insert(...Array.from({ length: 31 }, (_, i) => (i * 17) % 31), 5, 5);
  const out: unknown[] = [nums.size, nums.height, [...nums.walk()].join(' ')];
  const words = new AVL<string>((a, b) => a.localeCompare(b));
  words.insert('pear', 'Apple', 'apple', 'fig', 'date', 'éclair', 'zoo', 'Zebra');
  out.push([...words.walk()], words.height, words.root?.value, words.root?.left?.value);
  const small = new AVL<number>().insert(1, 2, 3, 4, 5, 6, 7);
  const oldRoot = small.root!;
  small.insert(8, 9, 10, 11, 12, 13, 14, 15);
  out.push(oldRoot.value, oldRoot.height, small.root === oldRoot, small.root!.value, JSON.stringify(small.root!.left));
  return JSON.stringify(out);
}
