export function probe() {
  const m = /(?<a>x)/.exec('x');
  const g = m.groups;
  return ['toString' in g, 'a' in g, 'constructor' in g, Object.keys(g).join(',')].join('|');
}
