function put(o: any, k: any, v: any): any { o[k] = v; return o; }
const keyed = (o: any, k: string | number, v: any): any => { o[k as any] = v; return o; };
export function probe(): string { const a: number[] = []; put(a, 2, 1); const b: any = keyed([], 1, 2); return [a.length, 0 in a, a[2], b.length, 0 in b].join("|"); }
