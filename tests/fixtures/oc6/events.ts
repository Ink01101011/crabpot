class E { hs: any[] = []; on(h: any) { this.hs.push(h); } off(h: any) { this.hs = this.hs.filter((x) => x !== h); } fire(v: number) { for (const h of this.hs) h(v); } }
class A { got: number[] = []; constructor(e: E) { this.on = this.on.bind(this); e.on(this.on); } on(v: number) { this.got.push(v); } }
const e = new E(); const a = new A(e), b = new A(e); e.fire(1); e.off(a.on); e.fire(2); console.log(a.got.join(), b.got.join());
export {};
