// J105-NGX (Q-NGR-1 = A): in a package imported by Python, process.exitCode is refused loudly.
export function probe(): void {
  process.exitCode = 2;
}
