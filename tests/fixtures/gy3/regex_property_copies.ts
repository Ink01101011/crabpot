// J105-GY4: copies of a literal with a property escape: `new RegExp`, other flags, the splitter, a clone.
const LETTER = /\p{Lu}/u;
const text = 'aB1ก2Éé𝒳p{Lu}';
const show = (r: RegExp): unknown[] => [r.source, r.flags, String(r), r.lastIndex, r.test(text), r.lastIndex, text.replace(r, '_')];
export function probe(): string {
  const out: unknown[] = [];
  for (const flags of [undefined, '', 'u', 'g', 'gu', 'iu', 'dgimsuy', 'y', 'su'])
    for (const r of [LETTER, /[^\p{L}\d]/gu, /\P{Lu}/u, /^[\p{Ll}-]+(?<n>\p{Lu})/u]) out.push(show(new RegExp(r, flags)));
  const late = /\p{Nd}/gu;
  late.lastIndex = 4;
  const copy = new RegExp(late);
  out.push([copy === late, copy.lastIndex, late.lastIndex, copy.exec(text)!.index + 1, late.exec(text)!.index + 1]);
  const again = new RegExp(new RegExp(new RegExp(LETTER, 'g'), 'giu'), 'u');
  out.push([again.source, again.flags, again.exec(text)![0].length + 1, 'xÉ'.search(again) + 1]);
  for (const r of [/\p{Nd}/u, /\p{Nd}/gu, /(\p{Nd})/u, /\p{Nd}/uy, /\p{Nd}/du, /\P{L}+/iu, /(?=\p{Lu})/u, new RegExp(late, 'u')])
    out.push([text.split(r), text.split(r, 2).length + 1, r.lastIndex, ''.split(r)]);
  late.lastIndex = -1;
  out.push([text.split(late).join('|'), late.lastIndex]);
  out.push([...text.matchAll(late)].map((m) => m.index! + 1));
  out.push([text.replaceAll(new RegExp(late), (d) => `<${Number(d) + 1}>`), text.match(new RegExp(LETTER, 'gu'))!.length + 1]);
  const clone = structuredClone(LETTER);
  out.push([clone.source, clone.test('É'), new RegExp(clone).test('é'), new RegExp(clone, 'iu').test('é')]);
  return JSON.stringify(out);
}
