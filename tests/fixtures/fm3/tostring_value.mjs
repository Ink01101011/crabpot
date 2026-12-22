const ts = Object.prototype.toString;
export function probe() {
  return [ts.call([]), ts.call(null), ts(), ts.name, ts.length, String(ts), typeof ts].join('|');
}
