// J105-NGX (B1): process.env falls through to Object.prototype for a name the environment does not hold; a name
// it holds (here `toString`) is the variable's value.
// env: toString=set
export function probe(): void {
  console.log('toString' in process.env, 'hasOwnProperty' in process.env, 'constructor' in process.env);
  console.log(process.env.toString, '__proto__' in process.env, 'NGX_NOT_SET' in process.env);
}
