// J105-NG2 / J105-NG2X: Node v26.13.0's host answers, read by scripts/gen-url-idna.py (which runs this). Every code
// point but the surrogates is probed (ASCII only for its bidi group). Each answer is a parse of `http://<label>/`.
//   map: [cp, M]: M is cp's mapping (cp itself when valid, '' when ignored), read as the hostname, decoded with
//        domainToUnicode, of the first of CONTEXTS whose label parses, with the context taken off again. A code
//        point no context parses is left out: the URL fails wherever it stands (disallowed, or mapped to text the
//        host may not hold).
//   probe: [cp, bits] for each valid code point (and each ASCII one a host holds as itself) but the two joiners: bit k
//        set when LABELS[k], the code point in place of X, parses. The generator reads the bidi group, the
//        label-start rule and the joiner lists (ContextJ) from these bits.
//   With a second argument (a JSON list of labels, written by the generator): the decoded hostname of each label's
//   URL, or null when it fails.
import { domainToUnicode } from 'node:url';
import { readFileSync, writeFileSync } from 'node:fs';
if (process.argv[3]) {
  const hosts = JSON.parse(readFileSync(process.argv[3], 'utf8')).map((label) => {
    try { return domainToUnicode(new URL('http://' + label + '/').hostname); } catch { return null; }
  });
  writeFileSync(process.argv[2], JSON.stringify(hosts));
  process.exit(0);
}
const CONTEXTS = [['0', 'z'], ['\u05d0', ''], ['\u05d0', '\u05d0'], ['\u0628', '\u0628'], ['\u0915\u094d', '']];
const LABELS = [
  'X\u05d0',          // 0: may lead a right-to-left label
  'Xz',               // 1: may lead a left-to-right label
  '\u05d0X\u05d0',    // 2: allowed inside a right-to-left label
  '\u05d0X',          // 3: may end a right-to-left label (or is NSM)
  '\u05d0X\u0660',    // 4: as 2, and not EN (beside an AN)
  'aX',               // 5: does not make a label right-to-left (not R, AL or AN)
  '\u05d0X1',         // 6: as 2, and not AN (beside an EN)
  '0X\u200d',         // 7: a virama (U+200D after it)
  '0X0\u200c\u0628',  // 8: joining type L or D (before U+200C)
  '\u0628\u200c0X',   // 9: joining type R or D (after U+200C)
];
const parses = (label) => { try { new URL('http://' + label + '/'); return true; } catch { return false; } };
const map = [], probe = [];
for (let cp = 0; cp <= 0x10ffff; cp++) {
  if (cp >= 0xd800 && cp <= 0xdfff) continue;
  const ch = String.fromCodePoint(cp);
  let M = null;
  if (cp < 0x80) {
    let host = null;
    try { host = new URL('http://0' + ch + 'z/').hostname; } catch { host = null; }
    if (host === '0' + ch.toLowerCase() + 'z') M = ch.toLowerCase();
  } else {
    for (const [pre, suf] of CONTEXTS) {
      let host;
      try { host = domainToUnicode(new URL('http://' + pre + ch + suf + '/').hostname); } catch { continue; }
      if (!host.startsWith(pre) || !host.endsWith(suf)) throw new Error('context changed: ' + cp.toString(16) + ' ' + host);
      M = host.slice(pre.length, host.length - suf.length);
      break;
    }
    if (M !== null) map.push([cp, M]);
  }
  if (M === ch && cp !== 0x200c && cp !== 0x200d && ch !== '.') {
    let bits = 0;
    LABELS.forEach((label, k) => { if (parses(label.replace('X', ch))) bits |= 1 << k; });
    probe.push([cp, bits]);
  }
}
writeFileSync(process.argv[2], JSON.stringify({ map, probe }));
console.log(map.length, probe.length, process.version);
