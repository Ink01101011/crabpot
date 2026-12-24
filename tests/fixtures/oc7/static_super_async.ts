class Base { static tag: any = 'b'; static n = 1; static who(x: any): any { return [this.tag, x]; } static async slow(x: any): Promise<any> { await null; return [this.tag, 's', x]; } }
class A extends Base {
  static tag: any = 'a';
  static async go(x: any): Promise<any> { await null; return super.who(x); }
  static async up(x: any): Promise<any> { return await super.slow(x); }
  static async now(x: any): Promise<any> { return super.who(x); }
  static async both(x: any): Promise<any> { const f = (y: any) => super.who(y); await null; return [this.tag, f(x)]; }
}
class B extends A { static tag: any = 'c'; static async go(x: any): Promise<any> { return super.go([x]); } }
const er = async (f: any): Promise<any> => { try { return await f(); } catch (e: any) { return e.name + ':' + e.message; } };
const main = async (): Promise<void> => {
  const out: any[] = [];
  for (const C of [A, B] as any[]) out.push(await C.go(1), await C.up(2), await C.now(3), await C.both(4));
  const h: any = A.up;
  out.push(await A.go(1), await B.go(1), await B.up(1), await er(() => h(1)), await h.call(B, 1));
  console.log(JSON.stringify(out));
};
main();
