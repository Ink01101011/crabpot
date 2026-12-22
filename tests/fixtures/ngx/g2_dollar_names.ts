// J105-NGX (driver gate, semver): a `$` in a TypeScript name is spelled so Python parses it (until
// J105-NGX `$a` was written as it stands, Python that does not parse).
export function add($a: number, $0: number): number {
  const $b = $a + $0;
  return $b;
}
const $total = ($x: string, y: string): string => $x + y;
export function probe(): void {
  const $ = 1, $$ = 2, a$ = 3;
  console.log(add(1, 2), $total("p", "q"), $ + $$ + a$);
}
