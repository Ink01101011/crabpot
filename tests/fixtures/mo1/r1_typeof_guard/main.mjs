const req = typeof require === "function" ? require("node:fs") : null;
const mod = typeof module !== "undefined" && module.exports ? "cjs" : "esm";
export function probe() { return String(req) + "," + mod; }
