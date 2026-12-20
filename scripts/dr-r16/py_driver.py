import sys, json, copy, hashlib, importlib, decimal
parent, root = sys.argv[1], sys.argv[2]  # package parent dir, staged ex-workflow root
sys.path.insert(0, parent)
try:
    from ex_workflow._crabpot_runtime import _JS_UNDEFINED
except ImportError:  # J105-HP1: package mode (run.sh with CRABPOT_RUNTIME_PACKAGE), the installed crabpot_runtime
    from crabpot_runtime import _JS_UNDEFINED

def load(name):
    try:
        return importlib.import_module("ex_workflow." + name), None
    except Exception as e:  # noqa
        return None, f"{type(e).__name__}: {e}"

report_m, e1 = load("common.adlc.report")
grant_m, e2 = load("common.adlc.grant")
ledger_m, e3 = load("common.adlc.ledger")
ver_m, e4 = load("common.adlc.version")
gen_m, e5 = load("schema.generated")
adlc_m, e6 = load("schema.adlc")
print("LOAD", e1, e2, e3, e4, e5, e6, file=sys.stderr)

def num(x):
    """Format a number as JS Number#toString does."""
    if isinstance(x, bool): return "true" if x else "false"
    if isinstance(x, int): return str(x)
    if x != x or x in (float("inf"), float("-inf")): return "null"
    if x == 0: return "0"
    t = decimal.Decimal(repr(abs(x))).as_tuple()  # shortest round-trip digits
    digits = "".join(map(str, t.digits)).rstrip("0") or "0"
    n = len(t.digits) + t.exponent  # position of the decimal point
    k = len(digits)
    if k <= n <= 21: out = digits + "0" * (n - k)
    elif 0 < n <= 21: out = digits[:n] + "." + digits[n:]
    elif -6 < n <= 0: out = "0." + "0" * (-n) + digits
    else:
        ex = n - 1
        out = digits[0] + ("." + digits[1:] if k > 1 else "") + "e" + ("+" if ex >= 0 else "-") + str(abs(ex))
    return ("-" if x < 0 else "") + out

def ser(v):
    if v is None: return "null"
    if isinstance(v, bool): return "true" if v else "false"
    if isinstance(v, (int, float)): return num(v)
    if isinstance(v, str): return json.dumps(v, ensure_ascii=False)
    if isinstance(v, (list, tuple)):
        return "[" + ",".join("null" if x is _JS_UNDEFINED else ser(x) for x in v) + "]"
    if isinstance(v, dict):
        return "{" + ",".join(json.dumps(k, ensure_ascii=False) + ":" + ser(x) for k, x in v.items() if x is not _JS_UNDEFINED) + "}"
    raise TypeError(f"unserialisable {type(v).__name__}")

f = json.load(open(root + "/test/fixtures/adlc/cases.json", encoding="utf-8"))
T = "2026-12-18T00:10:00.000Z"
def keys(p): return [k.replace("~1", "/").replace("~0", "~") for k in p.split("/")[1:]]
def edit(r, p, v, remove):
    ks = keys(p); last = ks.pop(); at = r
    for k in ks: at = at[int(k)] if isinstance(at, list) else at[k]
    if remove: del at[last]
    else: at[last] = copy.deepcopy(v)
def prepare(c):
    b = copy.deepcopy(f["base"])
    for p, v in (c.get("set") or {}).items(): edit(b, p, v, False)
    for p in c.get("remove") or []: edit(b, p, None, True)
    return b
def codeset(r): return [] if r["ok"] else sorted({x["code"] for x in r["rejections"]})

class Refused(Exception): pass

def run(c, b):
    k = c["check"]
    if k == "document":
        return adlc_m.read_contract_document(c["document"], b["dispatch"] if c["document"] == "DispatchEnvelope" else b["report"]), {}
    if k == "report":
        read = adlc_m.read_contract_document("ExecutionReport", b["report"])
        if not read["ok"]: return read, {}
        ctx = {"dispatch": b["dispatch"], "attempt": b["attempt"], **b["context"]}
        r = report_m.check_report(read["value"], ctx)
        return r, ({"state": r["value"]["state"]} if r["ok"] else {})
    if k == "report-direct":
        ctx = {"dispatch": b["dispatch"], "attempt": b["attempt"], **b["context"]}
        r = report_m.check_report(b["report"], ctx)
        return r, ({"state": r["value"]["state"]} if r["ok"] else {})
    if k == "ledger":
        ledger = {"lines": {}}
        for s in c.get("ops") or []:
            if s["op"] == "reserve": r = ledger_m.reserve(ledger, {"key": s["key"], "tokens": s["tokens"], "wallclockMs": s["wallclockMs"]}, T)
            elif s["op"] == "reconcile": r = ledger_m.reconcile(ledger, s["key"], s["usage"], T)
            else: r = ledger_m.release(ledger, s["key"], T)
            if not r["ok"]: return r, {}
            ledger = r["value"]
        return {"ok": True, "value": ledger}, {"totals": ledger_m.ledger_totals(ledger)}
    if k == "grant":
        return grant_m.check_grant(b["grant"], b["request"], c["now"], c["consumed"] if "consumed" in c else []), {}
    if k == "negotiate":
        r = ver_m.negotiate_contract_version(c["offered"] if "offered" in c else [])
        return r, ({"version": r["value"]} if r["ok"] else {})

out = []
for c in f["cases"]:
    try:
        r, extra = run(c, prepare(c))
        out.append(ser({"name": c["name"], "check": c["check"], "ok": r["ok"], "codes": codeset(r), "result": r, "extra": extra}))
    except Refused as e:
        out.append(json.dumps({"name": c["name"], "check": c["check"], "refused": str(e)}))
    except Exception as e:
        out.append(json.dumps({"name": c["name"], "check": c["check"], "error": f"{type(e).__name__}: {e}"}))
sys.stdout.write("\n".join(out) + "\n")
if gen_m:
    d = gen_m.ADLC_DEFINITIONS
    s = json.dumps(d, separators=(",", ":"), ensure_ascii=False)
    print("FINGERPRINT", hashlib.sha256(s.encode("utf-8")).hexdigest(), "bytes=%d" % len(s.encode()), file=sys.stderr)
    s2 = ser(d)
    print("FINGERPRINT_SER", hashlib.sha256(s2.encode("utf-8")).hexdigest(), file=sys.stderr)
