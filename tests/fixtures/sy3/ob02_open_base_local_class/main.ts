class A {
  who = 'a';
  hello(p: string): string { return p + ' ' + this.who; }
  get loud(): string { return this.who.toUpperCase(); }
}
function pick(): typeof A { return A; }
class C extends pick() {
  greet(): string { return (this as any).hello('hi') + '/' + (this as any).loud + '/' + String((this as any).zzz); }
  bad(): string { try { return (this as any).who(); } catch (e: any) { return e.name + ': ' + e.message; } }
}
export function probe(): string { const c = new C(); return JSON.stringify([c.greet(), c.bad(), c instanceof A]); }
