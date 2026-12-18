function deepFreeze<T>(value: T): T {
  if (typeof value === "object" && value !== null && !Object.isFrozen(value)) {
    for (const v of Object.values(value)) deepFreeze(v);
    Object.freeze(value);
  }
  return value;
}

const TABLE = deepFreeze({ levels: ["low", "high"], caps: { n: 2 } });
const ZERO = Object.freeze({ spent: 0 });

export function probe(): string {
  const plain: Record<string, number> = { a: 1 };
  const list = [1, 2];
  const out: unknown[] = [
    Object.isFrozen(TABLE),
    Object.isFrozen(TABLE.levels),
    Object.isFrozen(TABLE.caps),
    Object.isFrozen(ZERO),
    Object.isFrozen(plain),
    Object.isFrozen(list),
    Object.isFrozen(1),
    Object.isFrozen("s"),
    Object.isFrozen(null),
    Object.freeze(plain) === plain,
    Object.isFrozen(plain),
    Object.freeze(list) === list,
    Object.isFrozen(list),
    JSON.stringify(TABLE),
  ];
  try {
    Object.assign(plain, { b: 2 });
  } catch (e) {
    out.push(e instanceof TypeError ? "TypeError" : "?");
  }
  out.push(JSON.stringify(plain));
  // Every write shape on a frozen value throws Node's TypeError, the fast paths included.
  const fo: Record<string, number> = Object.freeze({ a: 1 });
  const fl: number[] = Object.freeze([1, 2, 3]);
  const caught: string[] = [];
  for (let i = 0; i < 2; i++) {
    try {
      fl.push(i);
    } catch (e) {
      caught.push(e instanceof TypeError ? e.message : "?");
    }
    try {
      fl[i] = 9;
    } catch (e) {
      caught.push(e instanceof TypeError ? e.message : "?");
    }
    try {
      fl[i] += 1;
    } catch (e) {
      caught.push(e instanceof TypeError ? e.message : "?");
    }
    try {
      fo.a = 2;
    } catch (e) {
      caught.push(e instanceof TypeError ? e.message : "?");
    }
    try {
      fo.b = 2;
    } catch (e) {
      caught.push(e instanceof TypeError ? e.message : "?");
    }
    try {
      fl.pop();
    } catch (e) {
      caught.push(e instanceof TypeError ? e.message : "?");
    }
  }
  out.push(JSON.stringify(caught));
  out.push(JSON.stringify(fl) + JSON.stringify(fo));
  return JSON.stringify(out);
}
