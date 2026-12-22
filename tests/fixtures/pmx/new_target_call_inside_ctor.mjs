const log = [];
function F() { log.push(new.target === F ? "n" : "p"); if (new.target) { F.call(this); } }
export function probe() { new F(); return log.join(""); }
