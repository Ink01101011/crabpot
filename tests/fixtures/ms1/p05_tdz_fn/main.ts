// A function called at module time before a `let` it reads is declared: ReferenceError (also typeof).
const log: string[] = [];
function readIt(): string {
  return String(state);
}
function typeIt(): string {
  return typeof state;
}
for (const f of [readIt, typeIt]) {
  try {
    log.push(f());
  } catch (e) {
    log.push((e as Error).name + ": " + (e as Error).message);
  }
}
let state = "ready";
log.push(readIt(), typeIt());

export function probe(): string {
  return JSON.stringify(log);
}
