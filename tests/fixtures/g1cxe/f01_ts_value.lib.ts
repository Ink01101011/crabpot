export function two(a: number, b: string): any { return [a, b === undefined].join(); }
export function opt(a: number, b?: string): any { return [a, b === undefined].join(); }
export const arrow = (a: number, b: string): any => [a, b === undefined].join();
export default function dflt(a: number, b: string): any { return [a, b === undefined].join(); }
export function rest(a: number, b: string, ...xs: number[]): any { return [a, b === undefined, xs.length].join(); }
export function none(): any { return "n"; }
export function selfish(this: any, a: string): any { return a === undefined; }
