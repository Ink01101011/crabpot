const h = function named(): string {
  // @ts-ignore
  try { named = 1; return 'assigned ' + typeof named; } catch (e: any) { return e.name + ': ' + e.message + ' ' + arguments.length; }
};
export function probe(): string {
  return h('function');
}
