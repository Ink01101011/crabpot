class Box {
  a: number;
  b: string;
  constructor() {
    this.a = 1;
    this.b = "two";
  }
}

export function probe(): string {
  const out: unknown[] = [
    Object.values({ x: 1, y: "s", z: [true] }),
    Object.values({ k: "c", j: "d" }),
    Object.values(["p", "q"]),
    Object.values("hi"),
    Object.values(new Box()),
    Object.values({}),
  ];
  try {
    Object.values(null as unknown as object);
  } catch (e) {
    out.push(e instanceof TypeError ? "TypeError" : "?");
  }
  return JSON.stringify(out);
}
