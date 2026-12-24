class P { x: any; constructor(x: string) { this.x = x } }
export function probe(): string { return String((Reflect.construct(P, []) as any).x) }
