export function probe(): string {
  let out = '';
  try {
    const early = new Later();
    out = 'built ' + typeof early;
  } catch (e) {
    out = (e as Error).name;
  }
  class Later {}
  return out + ' ' + (new Later() instanceof Later);
}
