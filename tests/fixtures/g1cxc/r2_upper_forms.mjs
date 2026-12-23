function up(x) { return x.toUpperCase(); }
const units = s => [...s].map(c => c.codePointAt(0).toString(16)).join('.');
export function probe() {
  return [up('\u00e9a'), 'x\u00e9y'.replace(/\u00e9/g, m => m.toUpperCase()), ['\u00e9', 'b'].map(s => s.toUpperCase()).join(), '\u00e9'.charAt(0).toUpperCase() + 'cole', '\u00c9'.toLowerCase().toUpperCase(), `${'\u00df'}`.toUpperCase()].map(units).join('|');
}
