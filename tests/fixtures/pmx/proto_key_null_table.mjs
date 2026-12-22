const TABLE = { __proto__: null, "%Alpha%": 1, beta: "b", toString: "own" };
const ALIASES = { __proto__: null, "%A%": ["%Alpha%", "x"] };
const QUOTES = { __proto__: null, double: '"', single: "'" };
const has = (o, k) => Object.prototype.hasOwnProperty.call(o, k);
function make(plain) { const obj = plain ? { __proto__: null } : {}; obj.k = 1; return obj; }
export function probe() {
  const n = make(true), p = make(false);
  return [
    TABLE["%Alpha%"], TABLE.beta, TABLE.toString, "constructor" in TABLE, has(TABLE, "beta"), has(TABLE, "__proto__"),
    Object.getPrototypeOf(TABLE) === null, Object.keys(TABLE).join(), JSON.stringify(TABLE),
    ALIASES["%A%"].join("/"), QUOTES["double"] + QUOTES.single, typeof QUOTES.hasOwnProperty,
    Object.getPrototypeOf(n) === null, Object.getPrototypeOf(p) === Object.prototype, "toString" in n, "toString" in p, JSON.stringify(n),
  ].join("|");
}
