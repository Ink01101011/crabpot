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
