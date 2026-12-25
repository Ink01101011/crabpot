function call(m: any) { return m.get("a", 1) + ":" + m.has("b", 2); }
export function probe(): string { return call(new Map([["a", 7]])); }
