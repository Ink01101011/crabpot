class E1 extends Error { code = 'E1'; }
class E2 extends E1 { constructor(m: string) { super(m); this.name = 'E2'; } }
export function probe() { const e = new E2('boom'); return [e instanceof E1, e instanceof Error, e.message, e.name, e.code, String(e)].join('|'); }
