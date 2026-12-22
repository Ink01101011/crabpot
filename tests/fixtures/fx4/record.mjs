// J105-FX4: Node's answer for each call of the fixture (`node record.mjs ./exits.ts <calls>`, the calls being
// the left sides of exits.node.txt), in the number model's spelling: a number that is an integer within
// 2^53 (not -0) is `i:<digits>` (Python's int), any other number `f:<String(v)>` (Python's float), a
// string as JSON, true/false, `undefined`.
import { readFileSync } from "node:fs";
const [fixture, callsFile] = process.argv.slice(2);
const m = await import(fixture);
const show = (v) =>
  Array.isArray(v) ? "[" + v.map(show).join(",") + "]"
  : typeof v === "number" ? (Number.isInteger(v) && Math.abs(v) <= 2 ** 53 && !Object.is(v, -0) ? "i:" + String(v) : "f:" + (Object.is(v, -0) ? "-0" : String(v)))
  : typeof v === "string" ? JSON.stringify(v)
  : typeof v === "boolean" ? String(v)
  : v === undefined ? "undefined"
  : v !== null && typeof v === "object" ? "{" + Object.entries(v).map(([k, x]) => k + ":" + show(x)).join(",") + "}"
  : String(v);
for (const call of readFileSync(callsFile, "utf8").split("\n").filter(Boolean)) {
  let r;
  try { r = show(new Function("m", "return m." + call)(m)); } catch (e) { r = "raise " + e.constructor.name; }
  console.log(call + " => " + r);
}
