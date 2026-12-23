function call(x: any) { return x.slice(1, 2, 3) + ":" + x.indexOf("c", 0, 9); }
export function probe(): string { return call("abc") + " " + call(["a", "b", "c"]); }
