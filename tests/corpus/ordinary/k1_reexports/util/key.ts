export const separator = '|';
export default function format(x: unknown): string { return typeof x === 'object' ? JSON.stringify(x) : `${typeof x}:${x}`; }
export function keyOf(...parts: unknown[]) { return parts.map((p) => format(p)).join(separator); }
