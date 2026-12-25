class P { x: any; constructor(x: string) { this.x = x } }
export { P };
export const all: any = { P };
export default P;
export function probe(): string { return String(new all.P().x) }
