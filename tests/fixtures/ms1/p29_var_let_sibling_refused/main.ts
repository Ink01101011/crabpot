// A block `let` and a `var` of the same name in one function (different blocks); refused.
function both(flag: boolean): string {
  if (flag) {
    let x = "block";
    return x;
  }
  var x = "fn";
  return x;
}

export function probe(): string {
  return JSON.stringify([both(true), both(false)]);
}
