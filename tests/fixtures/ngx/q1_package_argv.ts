// J105-NGX (Q-NGR-1 = A): in a package imported by Python, process.argv is refused loudly (no Node command line).
export function probe(): void {
  console.log(process.argv.length);
}
