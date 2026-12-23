export function add(a: number, b: number): number { return a + b; }
export function up(s: string): string { return s.toUpperCase(); }
export function len(xs: number[]): number { return xs.length; }
export async function later(a: number, b: string): Promise<any> { return [a, b === undefined].join(); }
