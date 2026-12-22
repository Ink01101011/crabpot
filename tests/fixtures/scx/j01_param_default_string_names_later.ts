function g({ a = 'b', b }: any): string { return String(a) + b }
function h({ o: { c } = { c: 2 } }: any): string { return String(c) }
export function probe(): string { return g({ b: 1 }) + h({}) }
