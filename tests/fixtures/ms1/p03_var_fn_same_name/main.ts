// A function declaration and a `var` of the same name: the var's assignment wins after it runs.
const log: unknown[] = [];
log.push(typeof dual);
var dual: any = 1;
function dual(): number {
  return 2;
}
log.push(typeof dual, dual);

export function probe(): string {
  return JSON.stringify(log);
}
