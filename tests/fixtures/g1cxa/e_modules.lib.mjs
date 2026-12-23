export const named = { a: 1 };
const listed = { b: 1 }, renamed = { c: 1 }, kept = { d: 1 };
export { listed, renamed as other };
export default { e: 1 };
export let live = { f: 1 };
export function make() { return { g: 1 }; }
export function keep() { return kept.d; }
export const box = { inner: { h: 1 } };
