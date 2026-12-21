// A `var` of a parameter's name keeps the argument (a redeclaration); refused (one Python local).
function keep(a: number): number {
  var a;
  return a;
}

export function probe(): string {
  return JSON.stringify([keep(4)]);
}
