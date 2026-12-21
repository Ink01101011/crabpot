// `var` in blocks, catch and switch is function-scoped and visible after them; redeclaration.
function shape(n: number): string {
  if (n > 0) {
    var sign = "pos";
  } else {
    var sign = "nonpos";
  }
  try {
    if (n === 2) throw new Error("two");
    var tried = "no throw";
  } catch (e) {
    var caught = (e as Error).message;
  }
  switch (n) {
    case 1:
      var label = "one";
      break;
    default:
      var label = "other";
  }
  var sign = sign + "!";
  return JSON.stringify([sign, tried, caught, label]);
}

export function probe(): string {
  return JSON.stringify([shape(1), shape(2), shape(-1)]);
}
