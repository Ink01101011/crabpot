export function run(f: any): any { return f(1); }
export const later = (n: number, f: unknown): any => (f as any)(n);
export function typed(f: (a: number, b: string) => any): any { return f(1, "b"); }
