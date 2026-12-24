class Node_<K, V> {
  prev: Node_<K, V> | null = null;
  next: Node_<K, V> | null = null;
  key: K; value: V; expires: number;
  constructor(key: K, value: V, expires: number) { this.key = key; this.value = value; this.expires = expires; }
}
class LRU<K, V> {
  private map = new Map<K, Node_<K, V>>();
  private head: Node_<K, V> | null = null;
  private tail: Node_<K, V> | null = null;
  static created = 0;
  hits = 0; misses = 0;
  limit: number; ttl: number; now: () => number;
  constructor(limit: number, { ttl = Infinity, now = () => Date.now() }: { ttl?: number; now?: () => number } = {}) {
    this.limit = limit; this.ttl = ttl; this.now = now; LRU.created++;
  }
  get size() { return this.map.size; }
  private unlink(n: Node_<K, V>) {
    if (n.prev) n.prev.next = n.next; else this.head = n.next;
    if (n.next) n.next.prev = n.prev; else this.tail = n.prev;
    n.prev = n.next = null;
  }
  private front(n: Node_<K, V>) {
    n.next = this.head;
    if (this.head) this.head.prev = n;
    this.head = n;
    this.tail ??= n;
  }
  set(key: K, value: V): this {
    const old = this.map.get(key);
    if (old) this.unlink(old);
    const n = new Node_(key, value, this.now() + this.ttl);
    this.map.set(key, n);
    this.front(n);
    while (this.map.size > this.limit) {
      const last = this.tail!;
      this.unlink(last);
      this.map.delete(last.key);
    }
    return this;
  }
  get(key: K): V | undefined {
    const n = this.map.get(key);
    if (!n || n.expires <= this.now()) { this.misses++; if (n) { this.unlink(n); this.map.delete(key); } return undefined; }
    this.hits++;
    this.unlink(n); this.front(n);
    return n.value;
  }
  *[Symbol.iterator](): Generator<[K, V]> {
    for (let n = this.head; n; n = n.next) yield [n.key, n.value];
  }
}
function memo(fn: (n: number) => bigint, cache: LRU<number, bigint>) {
  return (n: number): bigint => {
    const hit = cache.get(n);
    if (hit !== undefined) return hit;
    const v = fn(n);
    cache.set(n, v);
    return v;
  };
}
export function probe() {
  const out: unknown[] = [];
  let clock = Date.UTC(2026, 0, 1);
  const c = new LRU<string, number[]>(3, { ttl: 1000, now: () => clock });
  const arr = [1];
  c.set('a', arr).set('b', [2]).set('c', [3]);
  arr.push(9);
  out.push(c.get('a'), c.get('zz') ?? 'none');
  c.set('d', [4]);
  out.push([...c].map(([k, v]) => `${k}=${v}`), c.size);
  clock += 1000;
  out.push(c.get('a') === undefined, c.size, c.hits, c.misses, new Date(clock).toISOString());
  const fibs = new LRU<number, bigint>(100);
  const fib: (n: number) => bigint = memo((n) => n < 2 ? BigInt(n) : fib(n - 1) + fib(n - 2), fibs);
  out.push(String(fib(90)), fibs.hits, fibs.misses, LRU.created);
  const many = Array.from({ length: 4 }, (_, i) => new LRU<number, number>(i + 1));
  for (let i = 0; i < 6; i++) for (const m of many) m.set(i, i * i);
  out.push(many.map((m) => Object.fromEntries(m)), many.map((m) => m.size).reduce((a, b) => a + b, 0));
  return JSON.stringify(out);
}
