console.log("start", typeof later);
function later(a, b, $c) {
  return [a, b === undefined, $c === undefined].join(",");
}
const $x = 4;
class Box {
  constructor(v) {
    return { v };
  }
}
await null;
console.log("after", later(1), $x);
const b = new Box(5);
console.log("box", b.v, b instanceof Box);
async function g(p, q) {
  await null;
  return q === undefined ? "q undefined" : q;
}
console.log(await g(1));
for (const $i of [1, 2]) console.log("i", $i);
process.exitCode = 3;
console.log("end");
const $y = await Promise.resolve(2);
function readY(z) { return [$y, z === undefined].join(" "); }
console.log("y", readY());
