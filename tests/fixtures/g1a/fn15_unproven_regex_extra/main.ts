function run(r: any) { return r.test("abc", 1, 2) + " " + r.exec("abc", 5)?.[0]; }
export function probe(): string { return run(/b/); }
