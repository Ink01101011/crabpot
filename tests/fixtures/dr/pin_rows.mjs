// DR-T14 (#48), DR14: pins Node's answer for every research row of rows.json.
//   node tests/fixtures/dr/pin_rows.mjs [out.json] [node flags...]   (default out: rows.node.json)
// Each form (literal, dynamic) of each row runs in its OWN Node process, so no run sees the
// regexp tier-up another run caused (DR-T8F1R Minor 1). The probe wraps the row's body exactly as
// tests/dr_rows.rs does.
import fs from "node:fs";
import os from "node:os";
import path from "node:path";
import { execFileSync } from "node:child_process";
import { fileURLToPath } from "node:url";

const here = path.dirname(fileURLToPath(import.meta.url));
const out = process.argv[2] ?? path.join(here, "rows.node.json");
const flags = process.argv.slice(3);
const rows = JSON.parse(fs.readFileSync(path.join(here, "rows.json"), "utf8"));
const dir = fs.mkdtempSync(path.join(os.tmpdir(), "dr-rows-"));
const pinned = {};
for (const row of rows) {
  pinned[row.id] = {};
  for (const form of ["literal", "dynamic"]) {
    if (row[form] === undefined) continue;
    const file = path.join(dir, `${row.id}_${form}.ts`);
    fs.writeFileSync(file, `export function probe(): string {\n  ${row[form]}\n}\n`);
    const text = execFileSync(
      process.execPath,
      [...flags, "--no-warnings", "-e", `import(${JSON.stringify(file)}).then(m=>console.log(m.probe()))`],
      { encoding: "utf8" },
    );
    pinned[row.id][form] = text.replace(/\n$/, "");
  }
}
fs.rmSync(dir, { recursive: true });
// one row per line, the shape tests/dr_support's json_field reads
const lines = Object.entries(pinned).map(([id, forms]) => JSON.stringify({ id, ...forms }).replace(/^\{"id":"([^"]*)",?/, '{"id": "$1", ').replace(/,"(literal|dynamic)":/g, ', "$1": ').replace(/"(literal|dynamic)":/, '"$1": '));
fs.writeFileSync(out, "[\n" + lines.join(",\n") + "\n]\n");
