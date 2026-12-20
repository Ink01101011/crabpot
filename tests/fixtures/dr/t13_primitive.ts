// DR-T13F1: OrdinaryToPrimitive. A class whose valueOf and toString answer every return type (or are
// absent), under the hints default (+), string (template, String) and number (*, <).
function t(f: () => unknown): unknown {
  try { return f(); } catch (e) { return "E:" + (e as Error).name + ":" + (e as Error).message; }
}
function show(v: unknown): string { return typeof v + ":" + String(v); }
class C0 {
  valueOf(): any { return 9; }
  toString(): any { return 9; }
}
class C1 {
  valueOf(): any { return 9; }
  toString(): any { return "s"; }
}
class C2 {
  valueOf(): any { return 9; }
  toString(): any { return true; }
}
class C3 {
  valueOf(): any { return 9; }
  toString(): any { return null; }
}
class C4 {
  valueOf(): any { return 9; }
  toString(): any { return undefined; }
}
class C5 {
  valueOf(): any { return 9; }
  toString(): any { return ({a: 1}); }
}
class C6 {
  valueOf(): any { return 9; }
  toString(): any { return 4n; }
}
class C7 {
  valueOf(): any { return 9; }
  toString(): any { return [7]; }
}
class C8 {
  valueOf(): any { return 9; }
}
class C9 {
  valueOf(): any { return "s"; }
  toString(): any { return 9; }
}
class C10 {
  valueOf(): any { return "s"; }
  toString(): any { return "s"; }
}
class C11 {
  valueOf(): any { return "s"; }
  toString(): any { return true; }
}
class C12 {
  valueOf(): any { return "s"; }
  toString(): any { return null; }
}
class C13 {
  valueOf(): any { return "s"; }
  toString(): any { return undefined; }
}
class C14 {
  valueOf(): any { return "s"; }
  toString(): any { return ({a: 1}); }
}
class C15 {
  valueOf(): any { return "s"; }
  toString(): any { return 4n; }
}
class C16 {
  valueOf(): any { return "s"; }
  toString(): any { return [7]; }
}
class C17 {
  valueOf(): any { return "s"; }
}
class C18 {
  valueOf(): any { return true; }
  toString(): any { return 9; }
}
class C19 {
  valueOf(): any { return true; }
  toString(): any { return "s"; }
}
class C20 {
  valueOf(): any { return true; }
  toString(): any { return true; }
}
class C21 {
  valueOf(): any { return true; }
  toString(): any { return null; }
}
class C22 {
  valueOf(): any { return true; }
  toString(): any { return undefined; }
}
class C23 {
  valueOf(): any { return true; }
  toString(): any { return ({a: 1}); }
}
class C24 {
  valueOf(): any { return true; }
  toString(): any { return 4n; }
}
class C25 {
  valueOf(): any { return true; }
  toString(): any { return [7]; }
}
class C26 {
  valueOf(): any { return true; }
}
class C27 {
  valueOf(): any { return null; }
  toString(): any { return 9; }
}
class C28 {
  valueOf(): any { return null; }
  toString(): any { return "s"; }
}
class C29 {
  valueOf(): any { return null; }
  toString(): any { return true; }
}
class C30 {
  valueOf(): any { return null; }
  toString(): any { return null; }
}
class C31 {
  valueOf(): any { return null; }
  toString(): any { return undefined; }
}
class C32 {
  valueOf(): any { return null; }
  toString(): any { return ({a: 1}); }
}
class C33 {
  valueOf(): any { return null; }
  toString(): any { return 4n; }
}
class C34 {
  valueOf(): any { return null; }
  toString(): any { return [7]; }
}
class C35 {
  valueOf(): any { return null; }
}
class C36 {
  valueOf(): any { return undefined; }
  toString(): any { return 9; }
}
class C37 {
  valueOf(): any { return undefined; }
  toString(): any { return "s"; }
}
class C38 {
  valueOf(): any { return undefined; }
  toString(): any { return true; }
}
class C39 {
  valueOf(): any { return undefined; }
  toString(): any { return null; }
}
class C40 {
  valueOf(): any { return undefined; }
  toString(): any { return undefined; }
}
class C41 {
  valueOf(): any { return undefined; }
  toString(): any { return ({a: 1}); }
}
class C42 {
  valueOf(): any { return undefined; }
  toString(): any { return 4n; }
}
class C43 {
  valueOf(): any { return undefined; }
  toString(): any { return [7]; }
}
class C44 {
  valueOf(): any { return undefined; }
}
class C45 {
  valueOf(): any { return ({a: 1}); }
  toString(): any { return 9; }
}
class C46 {
  valueOf(): any { return ({a: 1}); }
  toString(): any { return "s"; }
}
class C47 {
  valueOf(): any { return ({a: 1}); }
  toString(): any { return true; }
}
class C48 {
  valueOf(): any { return ({a: 1}); }
  toString(): any { return null; }
}
class C49 {
  valueOf(): any { return ({a: 1}); }
  toString(): any { return undefined; }
}
class C50 {
  valueOf(): any { return ({a: 1}); }
  toString(): any { return ({a: 1}); }
}
class C51 {
  valueOf(): any { return ({a: 1}); }
  toString(): any { return 4n; }
}
class C52 {
  valueOf(): any { return ({a: 1}); }
  toString(): any { return [7]; }
}
class C53 {
  valueOf(): any { return ({a: 1}); }
}
class C54 {
  valueOf(): any { return 4n; }
  toString(): any { return 9; }
}
class C55 {
  valueOf(): any { return 4n; }
  toString(): any { return "s"; }
}
class C56 {
  valueOf(): any { return 4n; }
  toString(): any { return true; }
}
class C57 {
  valueOf(): any { return 4n; }
  toString(): any { return null; }
}
class C58 {
  valueOf(): any { return 4n; }
  toString(): any { return undefined; }
}
class C59 {
  valueOf(): any { return 4n; }
  toString(): any { return ({a: 1}); }
}
class C60 {
  valueOf(): any { return 4n; }
  toString(): any { return 4n; }
}
class C61 {
  valueOf(): any { return 4n; }
  toString(): any { return [7]; }
}
class C62 {
  valueOf(): any { return 4n; }
}
class C63 {
  valueOf(): any { return [7]; }
  toString(): any { return 9; }
}
class C64 {
  valueOf(): any { return [7]; }
  toString(): any { return "s"; }
}
class C65 {
  valueOf(): any { return [7]; }
  toString(): any { return true; }
}
class C66 {
  valueOf(): any { return [7]; }
  toString(): any { return null; }
}
class C67 {
  valueOf(): any { return [7]; }
  toString(): any { return undefined; }
}
class C68 {
  valueOf(): any { return [7]; }
  toString(): any { return ({a: 1}); }
}
class C69 {
  valueOf(): any { return [7]; }
  toString(): any { return 4n; }
}
class C70 {
  valueOf(): any { return [7]; }
  toString(): any { return [7]; }
}
class C71 {
  valueOf(): any { return [7]; }
}
class C72 {
  toString(): any { return 9; }
}
class C73 {
  toString(): any { return "s"; }
}
class C74 {
  toString(): any { return true; }
}
class C75 {
  toString(): any { return null; }
}
class C76 {
  toString(): any { return undefined; }
}
class C77 {
  toString(): any { return ({a: 1}); }
}
class C78 {
  toString(): any { return 4n; }
}
class C79 {
  toString(): any { return [7]; }
}
class C80 {
}
function make(): any[] {
  const objs: any[] = [];
  objs.push(new C0());
  objs.push(new C1());
  objs.push(new C2());
  objs.push(new C3());
  objs.push(new C4());
  objs.push(new C5());
  objs.push(new C6());
  objs.push(new C7());
  objs.push(new C8());
  objs.push(new C9());
  objs.push(new C10());
  objs.push(new C11());
  objs.push(new C12());
  objs.push(new C13());
  objs.push(new C14());
  objs.push(new C15());
  objs.push(new C16());
  objs.push(new C17());
  objs.push(new C18());
  objs.push(new C19());
  objs.push(new C20());
  objs.push(new C21());
  objs.push(new C22());
  objs.push(new C23());
  objs.push(new C24());
  objs.push(new C25());
  objs.push(new C26());
  objs.push(new C27());
  objs.push(new C28());
  objs.push(new C29());
  objs.push(new C30());
  objs.push(new C31());
  objs.push(new C32());
  objs.push(new C33());
  objs.push(new C34());
  objs.push(new C35());
  objs.push(new C36());
  objs.push(new C37());
  objs.push(new C38());
  objs.push(new C39());
  objs.push(new C40());
  objs.push(new C41());
  objs.push(new C42());
  objs.push(new C43());
  objs.push(new C44());
  objs.push(new C45());
  objs.push(new C46());
  objs.push(new C47());
  objs.push(new C48());
  objs.push(new C49());
  objs.push(new C50());
  objs.push(new C51());
  objs.push(new C52());
  objs.push(new C53());
  objs.push(new C54());
  objs.push(new C55());
  objs.push(new C56());
  objs.push(new C57());
  objs.push(new C58());
  objs.push(new C59());
  objs.push(new C60());
  objs.push(new C61());
  objs.push(new C62());
  objs.push(new C63());
  objs.push(new C64());
  objs.push(new C65());
  objs.push(new C66());
  objs.push(new C67());
  objs.push(new C68());
  objs.push(new C69());
  objs.push(new C70());
  objs.push(new C71());
  objs.push(new C72());
  objs.push(new C73());
  objs.push(new C74());
  objs.push(new C75());
  objs.push(new C76());
  objs.push(new C77());
  objs.push(new C78());
  objs.push(new C79());
  objs.push(new C80());
  objs.push({ valueOf: () => ({}), toString: () => 9 }, { valueOf: 5, toString: () => "x" }, { toString: 3 }, {});
  return objs;
}

export function probe(): string {
  const out: unknown[] = [];
  for (const o of make()) {
    out.push([
      t(() => show(3 + o)), t(() => show(o + 3)), t(() => show(o + o)), t(() => show(`${o}`)), t(() => show(String(o))),
      t(() => show(o * 2)), t(() => show(o < 5)), t(() => show("a" + o)), t(() => show([o].join(","))),
    ]);
  }
  return JSON.stringify(out);
}
