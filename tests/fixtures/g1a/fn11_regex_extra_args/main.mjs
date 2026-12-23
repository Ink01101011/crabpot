function makeRe() {
  return /a/;
}
export function probe() {
  const re = makeRe();
  try {
    return String(re.test('a', 'extra'));
  } catch (e) {
    return 'THREW ' + e.name;
  }
}
