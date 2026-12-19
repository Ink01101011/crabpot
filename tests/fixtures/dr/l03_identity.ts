export function probe(): string {
  const r = /a/;
  const g = /a/g;
  return JSON.stringify([/a/ === /a/, /a/g === /a/g, /a/ !== /a/, r === r, g !== /a/g, /a/i === r, "xay".replace(/a/g, "-")]);
}
