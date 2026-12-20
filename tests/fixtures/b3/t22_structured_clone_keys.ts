interface N {
  next?: N;
}

export function probe(): string {
  const nodes: N[] = [];
  for (let i = 0; i < 300; i++) {
    nodes.push({});
  }
  for (let i = 0; i + 1 < nodes.length; i++) {
    nodes[i].next = nodes[i + 1];
  }
  const rev = nodes.slice().reverse();
  const root: Record<string, N[]> = {};
  root["late"] = rev;
  root["10"] = [nodes[0]];
  root["2"] = [nodes[1]];
  root["b"] = [nodes[2]];
  root["4294967295"] = [nodes[3]];
  root["0"] = [nodes[4]];
  const c = structuredClone(root);
  return JSON.stringify([
    Object.keys(c),
    c["10"][0] === c["late"][299],
    c["0"][0] === c["late"][295],
    c["2"][0] === c["late"][298],
    c["10"][0].next === c["2"][0],
  ]);
}
