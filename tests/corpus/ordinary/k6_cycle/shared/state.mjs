export let counter = 0;
export const history = [];
export function inc(by = 1) { counter += by; history.push(counter); }
