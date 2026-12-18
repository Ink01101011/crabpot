interface Node {
  next?: Node;
  kids: Node[];
}

function chain(n: number): Node {
  const root: Node = { kids: [] };
  let cur = root;
  for (let i = 0; i < n; i++) {
    const nx: Node = { kids: [] };
    if (i % 2 === 0) {
      cur.next = nx;
    } else {
      cur.kids.push(nx);
    }
    cur = nx;
  }
  cur.next = root;
  return root;
}

function depth(root: Node): number {
  let d = 0;
  let cur = root;
  for (;;) {
    const nx = cur.next !== undefined ? cur.next : cur.kids[0];
    if (nx === undefined || nx === root) {
      return d;
    }
    cur = nx;
    d++;
  }
}

export function probe(): string {
  const out: unknown[] = [];
  for (const n of [1500]) {
    const a = chain(n);
    const c = structuredClone(a);
    out.push(depth(c), c === a);
  }
  return JSON.stringify(out);
}
