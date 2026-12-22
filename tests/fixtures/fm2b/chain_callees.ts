// J105-FM2b (FM1 spec 9.3): a callee in an optional chain that is not a function: V8 prints the
// chain's `?.` as written; a nullish link short-circuits the call.
interface A { z: () => number }
interface B { a: A; z: () => number }
function attempt(f: () => unknown): string {
  try { return String(f()); } catch (e) { return (e as Error).constructor.name + ': ' + (e as Error).message; }
}
function calls(o: B | undefined): string {
  return [attempt(() => o?.a.z()), attempt(() => o?.a?.z()), attempt(() => o!.a?.z()), attempt(() => o?.z())].join(' | ');
}
export function probe(): string {
  const bad: any = { a: { z: 5 }, z: 5 };
  const good: B = { a: { z: () => 1 }, z: () => 2 };
  return [calls(bad), calls(good), attempt(() => calls(undefined))].join(' / ');
}
