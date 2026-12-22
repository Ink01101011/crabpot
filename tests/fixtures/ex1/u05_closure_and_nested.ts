// J105-EX1 row 1: the zod shape: a counter in an enclosing function, decremented on the right of
// nested `||` / `&&` inside an arrow with a block body (a `def`, `nonlocal`), across calls.
export function probe(): string {
  let fast: any = undefined;
  let warm = 2;
  const allowed: any = { value: true };
  const parse = (x: number) => {
    if (x > 0 && (fast || (warm-- <= 0 && allowed.value))) {
      return "jit" + warm;
    }
    return "slow" + warm;
  };
  const out = [parse(1), parse(1), parse(1), parse(0), parse(1)];
  fast = 1;
  out.push(parse(1));
  return out.join(",");
}
