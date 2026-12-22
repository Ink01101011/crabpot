function f() { return [...arguments]; }
export function probe() { return JSON.stringify(f(1, 'a', null)); }
