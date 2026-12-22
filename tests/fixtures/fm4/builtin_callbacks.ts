export function probe(): string {
  const N = Number;
  const B = Boolean;
  return [['1', 'x', '2'].map(Number).join('|'), [0, 1, '', 'a'].filter(Boolean).length, ['1', '2'].map(N).join('|'),
    [0, 2].filter(B).join('|'), [1, 2].map(String).join('|')].join(',');
}
