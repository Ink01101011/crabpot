export function probe(): string {
  const o: any = { constructor: 5 };
  try { return String(new (o.constructor)()); } catch (e) { return (e as Error).constructor.name + ': ' + (e as Error).message; }
}
