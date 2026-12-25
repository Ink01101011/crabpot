// a static accessor above a class made in a function: `super.m()` calls what the getter answers.
function mk(tag: string): string {
  class A { static solo(x: any) { return 'A' + x; } static get val() { return 'v' + tag; } }
  class E extends A { static get solo() { return (x: any) => 'E' + tag + x; } }
  class F extends E { static solo(x: any) { return super.solo(x); } static v() { return super.val; } }
  class G extends A { static get solo() { return 5; } }
  class H extends G { static solo(x: any) { try { return super.solo(x); } catch (e: any) { return e.name + ':' + e.message; } } }
  class I extends A { static set solo(v: any) {} }
  class J extends I { static solo(x: any) { try { return super.solo(x); } catch (e: any) { return e.name + ':' + e.message; } } }
  class K extends A { static solo = (x: any) => 'K' + x; }
  class L extends K { static solo(x: any) { return super.solo(x); } }
  return [F.solo(1), F.v(), H.solo(1), J.solo(1), L.solo(1)].join('|');
}
export function probe(): string { return mk('a') + '/' + mk('b'); }
