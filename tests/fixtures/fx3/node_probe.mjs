// Run a fixture's exported probe() in Node (type stripping) and print its answer.
const m = await import(process.argv[2]);
console.log(m.probe());
