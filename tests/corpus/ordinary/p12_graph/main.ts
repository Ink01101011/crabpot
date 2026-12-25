class Graph<N extends string> {
  adj = new Map<N, Map<N, number>>();
  static from<N extends string>(edges: [N, N, number?][]): Graph<N> {
    const g = new Graph<N>();
    for (const [a, b, w = 1] of edges) g.link(a, b, w);
    return g;
  }
  link(a: N, b: N, w: number) {
    if (!this.adj.has(a)) this.adj.set(a, new Map());
    if (!this.adj.has(b)) this.adj.set(b, new Map());
    this.adj.get(a)!.set(b, w);
  }
  get nodes(): N[] { return [...this.adj.keys()]; }
  neighbours(n: N) { return this.adj.get(n) ?? new Map<N, number>(); }
  bfs(start: N) {
    const seen = new Set<N>([start]);
    for (const n of seen) for (const [m] of this.neighbours(n)) seen.add(m);
    return [...seen];
  }
  topo(): N[] | null {
    const state: { [k: string]: 1 | 2 } = {};
    const order: N[] = [];
    const visit = (n: N): boolean => {
      if (state[n] === 2) return true;
      if (state[n] === 1) return false;
      state[n] = 1;
      for (const m of this.neighbours(n).keys()) if (!visit(m)) return false;
      state[n] = 2;
      order.unshift(n);
      return true;
    };
    return this.nodes.every(visit) ? order : null;
  }
  dijkstra(start: N) {
    const dist = new Map<N, number>(this.nodes.map((n) => [n, Infinity]));
    dist.set(start, 0);
    const todo = new Set(this.nodes);
    while (todo.size) {
      const [u] = [...todo].sort((a, b) => dist.get(a)! - dist.get(b)!);
      todo.delete(u);
      if (dist.get(u) === Infinity) break;
      for (const [v, w] of this.neighbours(u)) {
        const alt = dist.get(u)! + w;
        if (alt < dist.get(v)!) dist.set(v, alt);
      }
    }
    return Object.fromEntries(dist);
  }
}
class DisjointSet {
  parent: Int32Array;
  constructor(n: number) { this.parent = new Int32Array(n).map((_, i) => i); }
  find(x: number): number { return this.parent[x] === x ? x : (this.parent[x] = this.find(this.parent[x])); }
  union(a: number, b: number) { const [x, y] = [this.find(a), this.find(b)]; if (x !== y) this.parent[x] = y; return x !== y; }
}
export function probe() {
  const g = Graph.from<string>([['a', 'b', 4], ['a', 'c'], ['c', 'b', 2], ['b', 'd', 5], ['e', 'a'], ['c', 'd', 8], ['10', '2'], ['2', 'a', 0]]);
  const out: unknown[] = [g.nodes, g.bfs('a'), g.topo(), g.dijkstra('a'), g.dijkstra('e')];
  const n = g.neighbours('a');
  g.link('a', 'd', 100);
  out.push([...n], g.neighbours('zz').size);
  g.link('d', 'e', 1);
  out.push(g.topo(), g.topo()?.length ?? 'cycle');
  const ids = g.nodes;
  const ds = new DisjointSet(ids.length);
  const edges = [...g.adj].flatMap(([a, m]) => [...m].map(([b, w]) => ({ a, b, w }))).sort((x, y) => x.w - y.w || x.a.localeCompare(y.a) || (x.b < y.b ? -1 : 1));
  const mst = edges.filter(({ a, b }) => ds.union(ids.indexOf(a), ids.indexOf(b)));
  out.push(mst.map(({ a, b, w }) => a + b + w), mst.reduce((s, e) => s + e.w, 0), Array.from(ds.parent), JSON.stringify(ds));
  return JSON.stringify(out);
}
