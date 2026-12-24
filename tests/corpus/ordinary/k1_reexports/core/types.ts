export const Level = { Low: 1, High: 2 } as const;
export class CacheError extends Error { constructor(msg: string) { super(msg); this.name = 'CacheError'; } }
export let generation = 0;
export function bump() { generation += 1; return generation; }
