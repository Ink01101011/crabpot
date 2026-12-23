export function probe() {
  const xs = ['foo\u{1F600}Bar', 'stra\u00dfe', '\u0149x', '\ufb03', '\u01c6', '\u0390', '\u1fb3', '\u{10428}', '\u0131i\u0130', '\u03c3\u03c2\u03a3', 'e\u0301', '\ud800a', 'a\udc00', '\u10d0', '\u019b\u0264\ua7cd\ua7db', '\u{10d70}\u{16ebb}', '\u1c8a', '\u00b5\u00ff', '\u1e96', '\u0345'];
  const out = [];
  for (const x of xs) { const y = x, u = x.toUpperCase(); out.push([...u].map(c => c.codePointAt(0).toString(16)).join('.'), y === x, u.toUpperCase() === u, u.length); }
  return out.join(' ');
}
