class P { x: any; constructor(x: string) { this.x = x } }
export function probe(): string { const p = new P('a'); return p.x + String(p instanceof P) + P.name }
