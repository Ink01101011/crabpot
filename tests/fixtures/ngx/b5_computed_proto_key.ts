// J105-NGX (B5): a computed `['__proto__']` key is an own property in JS (only the plain `__proto__:` form links
// the prototype), so it compiles and prints as Node.
export function probe(): void {
  const o = { ['__proto__']: 1, a: 2 };
  console.log(Object.keys(o).join(','), JSON.stringify(o));
}
