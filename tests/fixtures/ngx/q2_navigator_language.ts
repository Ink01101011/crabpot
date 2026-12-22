// env: LANG=de_DE.UTF-8 LC_CTYPE=it_IT
// J105-NGX (Q-NGR-2 = A): navigator.language / languages are ICU's default locale (LANG here; LC_CTYPE is not
// read), one frozen array; a later process.env.LANG does not move them (Node fixes the locale at startup).
export function probe(): void {
  process.env.LANG = 'fr_FR';
  const langs = navigator.languages;
  console.log(navigator.language, langs, langs === navigator.languages, Object.isFrozen(langs), langs.length);
  try {
    (langs as any).push('x');
  } catch (e) {
    console.log((e as Error).name);
  }
}
