// J105-NGX (B3): Node decides the colors at every console call, a lone string included, so FORCE_COLOR beside
// NO_COLOR gives its warning (on the next tick) even when only strings are printed. Refused until the job queue
// exists (AS); never printed silently without the warning.
// env: FORCE_COLOR=1 NO_COLOR=1
export function probe(): void {
  console.log('hi');
  console.log('a', 'b');
}
