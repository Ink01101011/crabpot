class E1 extends Error { constructor(m: string) { super(m); this.name = 'E1'; } }
const V: any = new E1('x');
export class X extends V { }
export function probe() { return 'made'; }
