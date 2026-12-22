// J105-EX1 row 3: the kleur shape: module-level `let`s destructured inside a top-level `if`, from
// `x || {}`, and read by an exported function.
let FORCE: any, DISABLE: any, NO: any, TERM: any = "keep";
const env: any = { FORCE: "1", TERM: "dumb" };
if (typeof env === "object") {
  ({ FORCE, DISABLE, NO, TERM } = env || {});
}
export function probe(): string {
  return [FORCE, DISABLE, NO, TERM].map((x) => String(x)).join(",");
}
