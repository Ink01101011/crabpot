// program: one --two
// J105-NGX (Q-NGR-1 = A): a compiled program entry: process.argv is Node's shape [execPath, scriptPath, ...args]
// and process.exitCode becomes the exit status (modulo 256) when the program ends.
const argv = process.argv;
console.log(argv.length, argv === process.argv, typeof argv[0], argv[1].startsWith('/'), argv.slice(2));
console.log(process.exitCode);
process.exitCode = '7' as any;
console.log(typeof process.exitCode, process.exitCode);
for (const bad of [1.5, 'a', true, null, 2 ** 53, 'it\'s', 'a much longer string than twenty-eight units', [1], {}]) {
  try {
    process.exitCode = bad as any;
    console.log('set', process.exitCode);
  } catch (e) {
    console.log((e as any).code, (e as Error).name, (e as Error).message);
  }
}
process.exitCode = 300;
console.log(process.exitCode);
