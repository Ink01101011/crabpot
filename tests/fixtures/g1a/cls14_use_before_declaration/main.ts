export function probe(): string {
  function early() {
    return new Late();
  }
  let out = '';
  try {
    early();
    out = 'built';
  } catch (e) {
    out = (e as Error).name;
  }
  class Late {}
  return out + ' ' + (early() instanceof Late);
}
