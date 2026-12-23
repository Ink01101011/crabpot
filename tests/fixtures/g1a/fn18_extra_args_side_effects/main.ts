function call(x: any, log: string[]) { return x.slice((log.push("a"), 1), (log.push("b"), 2), (log.push("c"), 3)); }
export function probe(): string { const log: string[] = []; const r = call("xyz", log); return r + " " + log.join(""); }
