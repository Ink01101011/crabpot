// J105-MA3: an ambient `declare const|let` is TypeScript only (Node strips it): it binds no
// runtime name, and a type may still name it (`typeof dummy`).
declare const dummy: unique symbol;
declare let hostValue: string;

type Tagged<T> = T | typeof dummy;

function tag(n: number): Tagged<number> {
  return n * 2;
}

export function probe(): string {
  const v: Tagged<number> = tag(3);
  return JSON.stringify([v, typeof v, "ok"]);
}
