// J105-NG2: Node's answer for each `p<NN>` function of the fixture (`node record.mjs ./url.ts`), one line each:
// `<name> => <JSON.stringify of the answer>`, or `<name> => throw <name>: <message>`.
const m = await import(process.argv[2]);
for (const name of Object.keys(m).filter((k) => /^p\d+[a-z]?$/.test(k)).sort()) {
  let r;
  try { r = JSON.stringify(m[name]()); } catch (e) { r = "throw " + e.name + ": " + e.message; }
  console.log(name + " => " + r);
}
