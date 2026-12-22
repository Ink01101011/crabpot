// env: FORCE_COLOR=1
// J105-NGX (NGR L6): a RegExp printed in color, Node's highlightRegExp: groups by depth, assertions, classes,
// escapes, quantifiers, alternation, flags.
export function probe(): void {
  console.log(/a(b)[c-d]+\d{2,3}|x/gi);
  console.log([/a/, /(?<n>x)\k<n>/u, /[^\]a-z]*?/, /a.b$^/m, /\//, /(?:a)(?=b)(?!c)(?<=d)(?<!e)/]);
  console.log({ s: /x{2,}?/s, t: /\u{1F600}[\u{1F600}-\u{1F601}]/u, u: /\x41[\x41-\x5a]\1(a)/ });
  console.log([/😀+é/, /a{2}?b{,5}c{3,}/, /a\{/, /((((((a))))))/, /\cJ\0\b\B/y]);
  console.log(/[a-]/, /[-a]/, /[\]-]/, /a{/, /\k<n/, /(?<a>.)(?<b>.)\k<b>/d);
}
