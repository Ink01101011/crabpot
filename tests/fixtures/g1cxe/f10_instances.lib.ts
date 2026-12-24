export function two(a: any, b: string): any { return [a, b === undefined].join(); }
export function counter(step: number, start: number): any { let n = start === undefined ? 0 : start; return () => (n += step); }
