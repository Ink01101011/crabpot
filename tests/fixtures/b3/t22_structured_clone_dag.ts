interface N {
  id: number;
  next?: N;
}

export function probe(): string {
  const nodes: N[] = [];
  for (let i = 0; i < 900; i++) {
    nodes.push({ id: i });
  }
  for (let i = 0; i + 1 < nodes.length; i++) {
    nodes[i].next = nodes[i + 1];
  }
  const m = new Map<N, string>([[nodes[0], "head"]]);
  const c = structuredClone({ all: nodes, m, again: nodes[450] });
  let d = 0;
  let cur = c.all[0];
  while (cur.next !== undefined) {
    cur = cur.next;
    d++;
  }
  const key = [...c.m.keys()][0];
  return JSON.stringify([d, cur === c.all[899], key === c.all[0], c.again === c.all[450], c.all[0] === nodes[0]]);
}
