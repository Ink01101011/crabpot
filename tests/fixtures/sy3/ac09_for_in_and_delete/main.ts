export function probe(): string {
  const o: any = { a: 1, get b() { return 2; } };
  const seen: string[] = [];
  for (const k in o) seen.push(k + '=' + o[k]);
  const del = delete o.b;
  return JSON.stringify([seen, del, Object.keys(o), o.b]);
}
