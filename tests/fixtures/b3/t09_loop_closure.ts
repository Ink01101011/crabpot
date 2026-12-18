function each(ids: string[], visit: (id: string) => void): void {
  for (const id of ids) visit(id);
}

export function probe(): string {
  const queue = ["a", "b"];
  const later: Array<() => string> = [];
  const seen: string[] = [];
  for (const id of queue) {
    const tag = id.toUpperCase();
    const next: string[] = [];
    each([id, tag], (x) => {
      next.push(x + "!");
    });
    seen.push(next.join(","));
    later.push(() => `${id}/${tag}/${next.length}`);
  }
  let i = 0;
  while (i < 2) {
    const k = i * 10;
    later.push(() => `k${k}`);
    i++;
  }
  return JSON.stringify([seen, later.map((f) => f())]);
}
