// J105-NGX (B1): reading an Object.prototype name the environment does not hold is Node's inherited function,
// which the subset does not model: refused at run time (as for a plain object), never `undefined`.
export function probe(): void {
  console.log(typeof process.env.constructor);
}
