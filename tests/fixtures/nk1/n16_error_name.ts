// An Error class whose name Python's NFKC respells: its name, String(err) and the class name are visible.
class Ｏops extends Error {
  constructor(m: string) {
    super(m);
    this.name = "Ｏops";
  }
}
class Ｂad extends Error {}
export function probe(): string {
  const o = new Ｏops("x");
  const b = new Ｂad("y");
  let caught = "";
  try { throw b; } catch (e) { caught = String(e) + "|" + (e instanceof Ｂad); }
  return JSON.stringify([o.name, String(o), b.name, caught]);
}
