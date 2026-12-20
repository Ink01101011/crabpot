export function join(items, sep) {
  let out = '';
  for (const item of items) {
    out = out === '' ? item : out + sep + item;
  }
  return out;
}
