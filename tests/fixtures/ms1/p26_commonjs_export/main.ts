// A CommonJS export at module level keeps its refusal (C01, job MS2).
export function probe(): string {
  return "x";
}
// @ts-ignore: CommonJS
module.exports.extra = 1;
