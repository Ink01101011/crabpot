// J105-NG2: Node v26.13.0's host answer for each code point, read by scripts/gen-url-idna.py (which runs this):
// P = the hostname of `http://0<cp>z/` decoded with domainToUnicode (the mapping, or null when the URL fails);
// A = 1 when `http://<cp>z/` parses (a code point that may not lead a label fails there);
// S = when P is null, the hostname of `http://<cp>/` decoded (null when that fails too): a code point that fails
// beside `0` but not alone (one mapped to a right-to-left letter) is left out of the table by the generator.
import { domainToUnicode } from 'node:url';
import { writeFileSync } from 'node:fs';
const ranges = [[0x80, 0xd7ff], [0xe000, 0xfffd], [0x1f000, 0x1faff]];
const out = [];
for (const [lo, hi] of ranges) for (let cp = lo; cp <= hi; cp++) {
  const ch = String.fromCodePoint(cp);
  let P, A, S = null;
  try { P = domainToUnicode(new URL('http://0' + ch + 'z/').hostname); } catch { P = null; }
  try { new URL('http://' + ch + 'z/'); A = 1; } catch { A = 0; }
  if (P === null) { try { S = domainToUnicode(new URL('http://' + ch + '/').hostname); } catch { S = null; } }
  out.push([cp, P, A, S]);
}
writeFileSync(process.argv[2], JSON.stringify(out));
console.log(out.length, process.version);
