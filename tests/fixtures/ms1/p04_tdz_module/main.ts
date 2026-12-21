// A module-level `let` read (and written) at module time before its declaration runs: Node's ReferenceError.
const log: string[] = [];
try {
  log.push(String(later));
} catch (e) {
  log.push((e as Error).name + ": " + (e as Error).message);
}
try {
  later = 3;
} catch (e) {
  log.push((e as Error).name + ": " + (e as Error).message);
}
let later = 7;
log.push(String(later));

export function probe(): string {
  return JSON.stringify(log);
}
