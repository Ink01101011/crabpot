// `var` in a typed function, in an arrow's body, written by a nested closure, read after a while loop.
function total(xs: number[]): number {
  var sum = 0;
  xs.forEach((x) => {
    sum += x;
  });
  var i = 0;
  while (i < xs.length) {
    var last = xs[i];
    i++;
  }
  return sum * 100 + (last ?? -1);
}

const pick = (flag: boolean): string => {
  if (flag) {
    var chosen = "yes";
  }
  return String(chosen);
};

export function probe(): string {
  return JSON.stringify([total([1, 2, 3]), total([]), pick(true), pick(false)]);
}
