const f = function () {
  // a function's arguments
  const s = "function arguments";
  return s + ':' + arguments.length + ':' + `function ${arguments.length}`;
};
export function probe(): string {
  return [f(), f(1)].join(' | ');
}
