// J105-FM2 row 1 (CM1's arity finding): a TypeScript function or constructor called with fewer
// arguments than it declares (an unannotated parameter, or a direct call of an annotated one).
function tok(name: string, value: string, isGlobal?: boolean) { return [name, value, isGlobal === undefined] }
function tok2(name, value, isGlobal) { return [name, value, isGlobal === undefined] }
class V { v: any; o: boolean; constructor(v, opts) { this.v = v; this.o = opts === undefined } }
function ann(a: number, b: number): string { return a + ':' + (b === undefined) }
let seen = 0
function bump(): number { seen += 1; return seen }
export function probe(): string {
  const f: any = ann
  return JSON.stringify([tok('a', 'b'), tok2('a', 'b'), new V(1).o, (ann as any)(1), (ann as any)(1, 2, bump(), bump()), seen])
}
