const tag = Symbol('t');
export function probe(): string {
  const o: any = { get [tag]() { return 'sym'; }, plain: 1 };
  return JSON.stringify([o[tag], Object.keys(o), Object.getOwnPropertySymbols(o).length]);
}
