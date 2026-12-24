class P { x: any; constructor(x: string) { this.x = x } }
export function probe(): string { const o: any = new P('q'); const C = o.constructor; const D = (Object.getPrototypeOf(o) as any).constructor; return String(new C().x) + String(new D().x) + String(C === P) }
