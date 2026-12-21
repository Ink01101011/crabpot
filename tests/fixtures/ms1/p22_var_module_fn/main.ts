// Module `var`s: hoisted (undefined until assigned), redeclared, assigned by functions and closures.
function peek(): string[] {
  return [typeof early, String(early), typeof plain];
}
const first = peek();
var early = 5;
var early = early + 1;
var plain: string;
var fromFn = (n: number): number => n * early;

function bump(): number {
  early = early * 10;
  [1].forEach(() => {
    plain = "set";
  });
  return early;
}

export function probe(): string {
  return JSON.stringify([first, early, bump(), plain, fromFn(2), peek()]);
}
