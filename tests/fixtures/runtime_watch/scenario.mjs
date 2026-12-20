// J105-HP1 row 5: what a Map and a Set answer to a walk that changes them. The Python test runs the same
// scenario on host-style subclasses that skip `__init__`, and must print the same lines.
const show = (label, value) => console.log(label + " " + JSON.stringify(value));
{
  const m = new Map([["a", 1], ["b", 2], ["c", 3]]);
  const seen = [];
  for (const [k, v] of m) {
    seen.push(k + v);
    if (k === "a") m.delete("b");
  }
  show("map delete during walk", seen);
}
{
  const m = new Map([["a", 1], ["b", 2]]);
  const seen = [];
  for (const [k] of m) {
    seen.push(k);
    if (seen.length === 1) m.clear();
  }
  show("map clear during walk", seen);
}
{
  const s = new Set(["x", "y", "z"]);
  const seen = [];
  for (const item of s) {
    seen.push(item);
    if (item === "x") s.delete("y");
  }
  show("set delete during walk", seen);
}
{
  const s = new Set(["x", "y"]);
  const seen = [];
  for (const item of s) {
    seen.push(item);
    if (item === "x") s.clear();
  }
  show("set clear during walk", seen);
}
{
  const s = new Set(["x", "y"]);
  show("set delete outside a walk", [s.delete("x"), s.delete("q"), [...s]]);
}
// J105-HPX (F-HPR-2): `forEach` on a subclass of Map (`cb(value, key)`) and of Set (`cb(item, item)`), changed
// during the walk. The Python side runs each on a subclass that skips `__init__` and on one that keeps it.
class Table extends Map {}
class Bag extends Set {}
for (const how of ["", " (base init)"]) {
  const m = new Table([["a", 1], ["b", 2], ["c", 3]]);
  const seen = [];
  m.forEach((v, k) => {
    seen.push(k + "=" + v);
    if (k === "a") {
      m.delete("b");
      m.set("z", 9);
    }
  });
  show("map subclass forEach" + how, seen);
  const s = new Bag(["x", "y", "z"]);
  const items = [];
  s.forEach((v, k) => {
    items.push(k + "=" + v);
    if (v === "x") s.delete("y");
  });
  show("set subclass forEach" + how, items);
}
