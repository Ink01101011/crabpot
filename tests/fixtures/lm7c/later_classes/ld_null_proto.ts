class Top { hasOwnProperty(x: any): any { return 'top ' + x; } }
export function probe(): string {
  const none: any = Object.create(null);
  none.a = 1;
  let n = 0;
  const out: any[] = [];
  for (const v of [none, new Top(), { a: 1 }, [1], 'ab'] as any[]) {
    for (const f of [() => v.hasOwnProperty('a'), () => v.hasOwnProperty('a', n++), () => v.toString()]) {
      try { out.push(String(f()).slice(0, 15)); } catch (e: any) { out.push(e.name + ': ' + e.message); }
    }
  }
  return JSON.stringify([n, ...out]);
}
export function later(): any {
  class Low { toString(): any { return 'low'; } }
  return String(new Low().toString());
}
