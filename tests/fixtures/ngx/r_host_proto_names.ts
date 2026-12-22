// J105-NGR rule: every host object answers `in` for Object.prototype's names (its chain reaches Object.prototype).
export function probe(): void {
  const hosts: [string, any][] = [
    ['process', process], ['env', process.env], ['stdout', process.stdout], ['stderr', process.stderr],
    ['navigator', navigator], ['console', console], ['versions', process.versions], ['release', process.release],
  ];
  for (const [name, host] of hosts) {
    const names = ['toString', 'hasOwnProperty', 'constructor', '__proto__', 'valueOf', 'isPrototypeOf'];
    console.log(name, names.map((k) => k in host).join(' '));
  }
}
