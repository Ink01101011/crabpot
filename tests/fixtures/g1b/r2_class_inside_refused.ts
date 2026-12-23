const f = function () {
  class A { m() { return 1; } }
  return new A().m() + arguments.length;
};
export function probe(): string {
  return String(f(1));
}
