// env: LANG=iw_IL.UTF-8
// J105-NGX (Q-NGR-2 = A): an alias ICU rewrites (iw -> he) is outside crabpot's port: refused loudly.
export function probe(): void {
  console.log(navigator.language);
}
