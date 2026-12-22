class Point { x = 1 }
function nameOf(f: unknown): string { return (f as { name: string }).name; }
export function probe(): string { return nameOf(Point) + '/' + nameOf(Math.max); }
