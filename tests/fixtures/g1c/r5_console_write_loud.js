// J105-G1C row 5 (neighbour, loud): a console member the subset does not model, or a value that is no function.
export function probe() {
  console.table = function () {};
  return 'set';
}
