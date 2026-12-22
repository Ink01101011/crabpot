// J105-NGX (NGR L4): util.inspect groups an array of more than six entries by column width, which Node asks ICU for:
// CJK and emoji are 2, combining and enclosing marks, format and C1 controls 0, U+00AD 1, regional indicators 2,
// a lone surrogate 1, and the text after the first non-ASCII character is measured in NFC.
export function probe(): void {
  console.log(['中文字', 'a', 'bb', 'ccc', 'dddd', 'eeeee', '漢', 'x', 'y', 'z', 'w', 'v']);
  console.log(['e\u0301\u0301', 'a\u20dd', '\u00ad\u00ad', '\u200b\u200d', '\u0085x', '\u3099\u302a', '\u{1F1EF}\u{1F1F5}', 'q']);
  console.log(['\u{1F600}', '\u{1F3FB}', 'A\u030a', '\u212b', '\u1100\u1161\u11a8', 'k\ud800', 'ab', 'abc', 'abcd', 'Ω']);
  console.log(['ｆｕｌｌ', 'ﾊﾝｶｸ', 'ᄀ', '가', '\u{20000}', '\u{E0001}', '\u{FE0F}', '\u2329', '\u303f', 'end', 'é']);
  const many: string[] = [];
  for (let i = 0; i < 30; i++) many.push('漢字'.repeat(i % 4) + 'x'.repeat(i % 3));
  console.log(many);
}
