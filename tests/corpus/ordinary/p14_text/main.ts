class WordStats {
  counts: { [word: string]: number } = {};
  total = 0;
  private static splitter = /[^\p{L}\p{N}']+/u;
  feed(text: string) {
    for (const w of text.toLowerCase().split(WordStats.splitter).filter((x) => x.length > 0)) {
      this.counts[w] = (this.counts[w] ?? 0) + 1;
      this.total++;
    }
    return this;
  }
  top(n: number) {
    return Object.entries(this.counts).sort(([a, x], [b, y]) => y - x || a.localeCompare(b)).slice(0, n);
  }
}
function* wrap(text: string, width: number) {
  let line = '';
  for (const word of text.split(/\s+/)) {
    if (line && line.length + word.length + 1 > width) { yield line; line = ''; }
    line = line ? `${line} ${word}` : word;
    while (line.length > width) { yield line.slice(0, width); line = line.slice(width); }
  }
  if (line) yield line;
}
const caesar = (s: string, k: number) => s.replace(/[a-z]/gi, (ch) => {
  const base = ch <= 'Z' ? 65 : 97;
  return String.fromCharCode(((ch.charCodeAt(0) - base + k + 26) % 26) + base);
});
class Rle {
  static encode(s: string) { return s.replace(/(.)\1*/gsu, (run, c) => `${run.length / c.length}${c}|`); }
  static decode(s: string) { return Array.from(s.matchAll(/(\d+)(.)\|/gsu), ([, n, c]) => c.repeat(+n)).join(''); }
}
export function probe() {
  const stats = new WordStats();
  const alias = stats.counts;
  const corpus = "The quick fox — THE lazy dog's den; naïve café, Café! constructor toString __proto__ 42 42 ชา ชาเย็น";
  stats.feed(corpus).feed('the end');
  const out: unknown[] = [stats.top(5), stats.total, alias.the, Object.keys(alias).length, alias.constructor, 'valueOf' in alias];
  out.push([...wrap(corpus, 12)], [...wrap('abcdefghijklmnop q', 5)]);
  const secret = caesar('Hello, World! zZ', 3);
  out.push(secret, caesar(secret, -3), caesar('abc', -27));
  const enc = Rle.encode('aaabccccd\n\n😀😀é');
  out.push(enc, Rle.decode(enc), Rle.decode(enc) === 'aaabccccd\n\n😀😀é', enc.length, '😀'.length, [...'a😀'].reverse().join(''));
  out.push('Straße'.toUpperCase(), 'İ'.toLowerCase().length, 'abc'.localeCompare('abd'), ' x '.trimEnd() + '|', 'a-b_c d'.split(/([-_ ])/));
  out.push('2026-12-24'.match(/(\d+)-(\d+)-(\d+)/)?.slice(1).map(Number), 'aaa'.replaceAll('a', '$&$&'), 'john smith'.replace(/(?<f>\w+) (?<l>\w+)/, '$<l>, $1 $$'));
  out.push(encodeURIComponent('a b&c=ü/'), decodeURIComponent('%E0%B8%8A'), [...'ab'].entries().next().value);
  return JSON.stringify(out);
}
