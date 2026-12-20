// A module-level `let` its module never assigns after its declaration.
export let alphabet = "0123456789abcdef";
let hidden = "xyz";
export { hidden as shown };
