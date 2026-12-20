import { readFileSync } from "node:fs";
import { createHash } from "node:crypto";
const R = process.argv[2]; // ex-workflow stage root
const imp = (p) => import(R + "/" + p);
const { checkReport } = await imp("src/common/adlc/report.ts");
const { checkGrant } = await imp("src/common/adlc/grant.ts");
const { ledgerTotals, reconcile, release, reserve } = await imp("src/common/adlc/ledger.ts");
const { negotiateContractVersion } = await imp("src/common/adlc/version.ts");
const { readContractDocument } = await imp("src/schema/adlc.ts");
const { ADLC_DEFINITIONS } = await imp("src/schema/generated.ts");
const file = JSON.parse(readFileSync(R + "/test/fixtures/adlc/cases.json", "utf8"));
const T = "2026-12-18T00:10:00.000Z";
const keys = (p) => p.split("/").slice(1).map((k) => k.replace(/~1/g, "/").replace(/~0/g, "~"));
function edit(root, pointer, value, remove) {
  const ks = keys(pointer); const last = ks.pop(); let at = root;
  for (const k of ks) at = at[k];
  if (remove) delete at[last]; else at[last] = structuredClone(value);
}
function prepare(c) {
  const b = structuredClone(file.base);
  for (const [p, v] of Object.entries(c.set ?? {})) edit(b, p, v, false);
  for (const p of c.remove ?? []) edit(b, p, undefined, true);
  return b;
}
const codeSet = (r) => (r.ok ? [] : [...new Set(r.rejections.map((x) => x.code))].sort());
function run(c, b) {
  switch (c.check) {
    case "document": return { result: readContractDocument(c.document, c.document === "DispatchEnvelope" ? b.dispatch : b.report), extra: {} };
    case "report": {
      const read = readContractDocument("ExecutionReport", b.report);
      if (!read.ok) return { result: read, extra: {} };
      const r = checkReport(read.value, { dispatch: b.dispatch, attempt: b.attempt, ...b.context });
      return { result: r, extra: r.ok ? { state: r.value.state } : {} };
    }
    case "report-direct": {
      const r = checkReport(b.report, { dispatch: b.dispatch, attempt: b.attempt, ...b.context });
      return { result: r, extra: r.ok ? { state: r.value.state } : {} };
    }
    case "ledger": {
      let ledger = { lines: {} };
      for (const s of c.ops ?? []) {
        const r = s.op === "reserve" ? reserve(ledger, { key: s.key, tokens: s.tokens, wallclockMs: s.wallclockMs }, T)
          : s.op === "reconcile" ? reconcile(ledger, s.key, s.usage, T) : release(ledger, s.key, T);
        if (!r.ok) return { result: r, extra: {} };
        ledger = r.value;
      }
      return { result: { ok: true, value: ledger }, extra: { totals: ledgerTotals(ledger) } };
    }
    case "grant": return { result: checkGrant(b.grant, b.request, c.now, "consumed" in c ? c.consumed : []), extra: {} };
    case "negotiate": { const r = negotiateContractVersion("offered" in c ? c.offered : []); return { result: r, extra: r.ok ? { version: r.value } : {} }; }
  }
}
const out = [];
for (const c of file.cases) {
  const { result, extra } = run(c, prepare(c));
  out.push(JSON.stringify({ name: c.name, check: c.check, ok: result.ok, codes: codeSet(result), result, extra }));
}
process.stdout.write(out.join("\n") + "\n");
const json = JSON.stringify(ADLC_DEFINITIONS);
process.stderr.write("FINGERPRINT " + createHash("sha256").update(json).digest("hex") + " bytes=" + Buffer.byteLength(json) + "\n");
