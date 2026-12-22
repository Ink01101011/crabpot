export async function probe() {
  try { await { then() { throw new RangeError('inside'); } }; } catch (e) { return e.constructor.name + ':' + e.message; }
  return 'none';
}
