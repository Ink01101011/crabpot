const run = (Array: any) => [Array(...[1]), new Array(...[1, 2]).n]; class K { n: any; constructor(...a: any[]) { this.n = a; } }
export const len = 1;
export function probe() { function F(this: any, ...a: any[]) { if (this) this.n = a; return a.length === 1 ? 'one' : undefined; } return JSON.stringify([run(F), new K(...[1]).n, new Array(...[1, 2]), len]); }
