// J105-CF1: a module-level switch with fall-through and a mid-case break writes module state.
let mode = 2;
let trace = "";
switch (mode) {
  case 1:
    trace += "one";
  case 2:
    trace += "two";
    if (mode === 2) break;
    trace += "never";
  default:
    trace += "default";
}
mode = 5;
switch (mode) {
  default:
    trace += "-d";
  case 9:
    trace += "-9";
}

export function probe(): string {
  return JSON.stringify([mode, trace]);
}
