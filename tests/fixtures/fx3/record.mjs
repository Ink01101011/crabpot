// J105-FX3: Node's answer for each call of the fixture, in the number model's spelling: a number
// that is an integer within 2^53 (not -0) is `i:<digits>` (Python's int), any other number
// `f:<String(v)>` (Python's float), a bigint `b:<digits>`, a string as JSON, true/false.
import { readFileSync } from "node:fs";
const [fixture, callsFile] = process.argv.slice(2);
const m = await import(fixture);
const show = (v) =>
  v !== null && typeof v === "object" && typeof v.next === "function" ? show([...v])
  : Array.isArray(v) ? "[" + v.map(show).join(",") + "]"
  : typeof v === "bigint" ? "b:" + String(v)
  : typeof v === "number" ? (Number.isInteger(v) && Math.abs(v) <= 2 ** 53 && !Object.is(v, -0) ? "i:" + String(v) : "f:" + (Object.is(v, -0) ? "-0" : String(v)))
  : typeof v === "string" ? JSON.stringify(v)
  : typeof v === "boolean" ? String(v)
  : v !== null && typeof v === "object" ? "{" + Object.entries(v).map(([k, x]) => k + ":" + show(x)).join(",") + "}"
  : String(v);
for (const call of readFileSync(callsFile, "utf8").split("\n").filter(Boolean)) {
  console.log(call + " => " + show(new Function("m", "return m." + call)(m)));
}
