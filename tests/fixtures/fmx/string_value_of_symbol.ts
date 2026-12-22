export function probe(): string {
  const S: any = String;
  const a = Symbol('a');
  const out: string[] = [S(a), [a, Symbol()].map(String).join(), S(Symbol.for('k')), S(), S(1)];
  return out.join('|');
}
