class E extends Error { constructor(m: string, o?: any) { super(m, o); this.cause = 'x'; } }
class F extends Error { cause = 1; constructor(m: string, o?: any) { super(m, o); } }
class G extends E { }
class H extends Error { constructor(m: string) { super(m); if (m === 'set') this.cause = 5; } }
class I extends E { cause = 7; }
const show = (e: any) => console.log(Object.keys(e).join(), JSON.stringify(e), JSON.stringify({ ...e }), e.cause, 'cause' in e);
for (const o of [{ cause: 0 }, { cause: undefined }, {}, undefined]) { show(new E('m', o)); show(new F('m', o)); show(new G('m', o)); show(new I('m', o)); }
show(new H('set')); show(new H('no')); const h: any = new H('no'); h.cause = 1; show(h); show(new Error('p', { cause: 3 }));
export {};
