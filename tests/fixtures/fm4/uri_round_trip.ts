const samples = ['plain', 'a b', 'ü/ก?x=1&y=😄#h', "-_.!~*'()", '100%', ''];
function tryIt(f: (s: string) => string, s: string): string {
  try { return f(s); } catch (e) { return (e as Error).name + ':' + (e as Error).message; }
}
export function probe(): string {
  const out: string[] = [];
  for (const s of samples) {
    const c = encodeURIComponent(s);
    const u = encodeURI(s);
    out.push([c, u, decodeURIComponent(c) === s, decodeURI(u) === s, decodeURI(c)].join(' '));
  }
  const fns = [encodeURI, decodeURIComponent];
  out.push(tryIt(decodeURIComponent, '%E0%A4%A'), tryIt(decodeURI, '%C0%80'), tryIt(encodeURIComponent, '\ud800x'));
  out.push(fns.map((f) => f.name + f.length).join(','));
  out.push(['a b', 'c/d'].map(encodeURIComponent).join('&'));
  return out.join(' ;; ');
}
