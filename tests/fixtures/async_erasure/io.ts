// J103-C1: Node's side of the `fetchValue` adapter of the async-erasure probe. crabpot does not
// compile this module; its row (`promise = true`) points Python at `adapters.py`'s `fetch_value`.
export async function fetchValue(v: number): Promise<number> {
  return v + 1;
}
