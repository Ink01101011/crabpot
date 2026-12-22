class A { x: number; constructor(x: number) { this.x = x; } }
const t = (f: () => unknown): string => { try { return String(f()); } catch (e) { return (e as Error).name + ': ' + (e as Error).message; } };
export function probe(): string {
  return [t(() => (new A(1) as any)()), t(() => (new Map() as any)(2))].join(' | ');
}
