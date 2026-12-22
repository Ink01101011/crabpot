class K {}
export function probe() {
  return [new Date(0).constructor === Date, [].constructor === Array, ({}).constructor === Object,
    /a/.constructor === RegExp, new Map().constructor === Map, new Set().constructor === Set,
    new K().constructor === K, [].constructor === Object].join(',');
}
