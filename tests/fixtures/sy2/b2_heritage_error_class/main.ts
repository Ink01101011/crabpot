class E extends Error { constructor(m: string) { super(m); this.name = 'E'; } }
const V: any = E;
class X extends V { }
export function probe() { const x: any = new X('m'); return [x.message, x instanceof E, x instanceof Error].join('|'); }
