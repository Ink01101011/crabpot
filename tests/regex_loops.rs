//! J105-PT5: a `matchAll` loop and a sticky `exec` / `test` loop run on Python's `re` where the pattern allows it, and
//! answer what Node does. Each `*_NODE` is what Node v26.13.0 answered for the probe above it, recorded once.
mod b3_support;
mod dr_support;

/// In both layouts: the runtime inside the module, and the shipped split one.
fn both(name: &str, file: &str, text: &str, node: &str) {
    let path = format!("src/{file}");
    let entry = file.split('.').next().unwrap();
    let node = &format!("{node}\n"); // `print` ends the line
    let sources = [(path.as_str(), text)];
    let inlined = b3_support::try_run_inlined(name, &sources, entry);
    assert_eq!(inlined.as_deref(), Ok(node.as_str()), "inlined");
    let split = b3_support::try_run_split(name, &sources, entry);
    assert_eq!(split.as_deref(), Ok(node.as_str()), "split");
}

const AGREE: &str = r##"const patterns = ["a", "a*", "(a)|(b)", "(a)(b)?", "^a", "a$", "\\bfoo\\b", "(?<=a)b", "(?<!a)b", "(?=b)", "(?!a)[ab]", "[^a]", ".", "\\s*", "(\\w+)=(\\d*)", "(?<k>\\w+)=(?<v>\\d+)?",
  "(a+)+b", "x|", "|x", "(?:)", "(a)?b", "\\S+", "[^\\s=]+", "(.)\\1", "A", "\\d{2,3}", "a.c", "(?:ab)+", "([a-z]+)\\s", "\\u{1f600}", "\\ude00", "$", "\\n"];
const flagSets = ["", "g", "y", "gy", "i", "gi", "iy", "m", "gm", "my", "u", "gu", "uy", "guy", "s", "sy", "dg", "dy"];
const subjects = ["", "aab b", "foo bar foo", "k=1 kk=22 z=", "a\nab\nb", "x😀y a=1😀", "aAaA 1234 abab", "กa b=2ก"];
const starts = [0, 1, 3, 100, 1.5];
const show = (m) => m === null ? null : [Array.isArray(m), m.length, m.index, m.input, m.groups === undefined ? "none" : JSON.stringify(m.groups), JSON.stringify(m), [...m].map((x) => x === undefined ? "undef" : x),
  m.indices === undefined ? "none" : JSON.stringify(m.indices), Object.keys(m).join()];
function one(p, f, s) {
  const out = [];
  for (const at of starts) {
    const r = new RegExp(p, f);
    r.lastIndex = at;
    const steps = [];
    for (let i = 0; i < 4; i++) { steps.push(show(r.exec(s))); steps.push(String(r.lastIndex)); }
    const t = new RegExp(p, f);
    t.lastIndex = at;
    for (let i = 0; i < 4; i++) steps.push(t.test(s), String(t.lastIndex));
    if (f.includes("g")) {
      const g = new RegExp(p, f);
      g.lastIndex = at;
      let n = 0;
      for (const m of s.matchAll(g)) { steps.push(show(m)); if (++n > 40) break; }
      steps.push(String(g.lastIndex));
    }
    const q = new RegExp(p, f);
    q.lastIndex = at;
    steps.push(s.match(q), String(q.lastIndex), s.search(q), s.split(q), s.replace(q, "<$&>"));
    out.push(steps);
  }
  return JSON.stringify(out);
}
function hash(t) { let h = 7; for (let i = 0; i < t.length; i++) h = (h * 31 + t.charCodeAt(i)) % 1000000007; return h; }
export function probe() {
  const out = [];
  for (const f of flagSets) {
    let line = "";
    for (const p of patterns) {
      try { for (const s of subjects) line += hash(one(p, f, s)) + ","; } catch (e) { line += e.name + e.message; }
    }
    out.push(f + ":" + hash(line));
  }
  return out.join(" ");
}
"##;
const AGREE_NODE: &str = r##":954896716 g:527605415 y:854591578 gy:306588296 i:326927763 gi:191445797 iy:187485313 m:213378943 gm:219822858 my:902295116 u:743354044 gu:269279241 uy:218944524 guy:553804204 s:154307423 sy:7729229 dg:243803327 dy:553377714"##;

/// Patterns the fast path takes and patterns it does not, under each flag set, from `lastIndex` values inside, at and past the
/// end and inside a surrogate pair: `exec`, `test`, `matchAll`, `match`, `search`, `split` and `replace`, one hash a flag set.
#[test]
fn every_pattern_flag_and_start_answers_as_node() {
    both("pt5-agree", "agree.mjs", AGREE, AGREE_NODE);
}

const SHAPE: &str = r##"export function probe(): string {
  const out: unknown[] = [];
  const s = "k=1 kk=22 z=";
  const kept: RegExpExecArray[] = [];
  for (const m of s.matchAll(/(\w+)=(\d+)?/g)) {
    const [whole, key, value] = m;
    const [, ...rest] = m;
    const { index, input, groups, length } = m;
    out.push([whole, key, value === undefined, rest, index, input, groups === undefined, length, Array.isArray(m), JSON.stringify(m), [...m], `${m}`, m.join("|"), m.slice(1), m.concat(["x"]), Object.keys(m), m.indexOf(key!), m.map((x) => x ?? "-"), m["index"], m[9] === undefined, m.at(-1) === undefined]);
    kept.push(m);
  }
  const first = kept[0]!;
  const alias = first;
  first.push("more");
  out.push(alias, alias.index, alias.input, alias.length, kept[1]![0], kept[1]!.index);
  const re = /(?<a>\w)(?<b>-)?/y;
  let m: RegExpExecArray | null;
  while ((m = re.exec("ab-c d")) !== null) out.push([m[0], m.index, re.lastIndex, m.groups!.a, m.groups!.b === undefined, { ...m.groups }]);
  out.push(re.lastIndex);
  const all = Array.from("a1b2".matchAll(/[a-z](\d)/g), (x) => x[1]! + String(x.index));
  const spread = [..."a1b2".matchAll(/[a-z](\d)/g)];
  out.push(all, spread, spread.length, spread.map((x) => x.index));
  return JSON.stringify(out);
}
"##;
const SHAPE_NODE: &str = r##"[["k=1","k",false,["k","1"],0,"k=1 kk=22 z=",true,3,true,"[\"k=1\",\"k\",\"1\"]",["k=1","k","1"],"k=1,k,1","k=1|k|1",["k","1"],["k=1","k","1","x"],["0","1","2","index","input","groups"],1,["k=1","k","1"],0,true,false],["kk=22","kk",false,["kk","22"],4,"k=1 kk=22 z=",true,3,true,"[\"kk=22\",\"kk\",\"22\"]",["kk=22","kk","22"],"kk=22,kk,22","kk=22|kk|22",["kk","22"],["kk=22","kk","22","x"],["0","1","2","index","input","groups"],1,["kk=22","kk","22"],4,true,false],["z=","z",true,["z",null],10,"k=1 kk=22 z=",true,3,true,"[\"z=\",\"z\",null]",["z=","z",null],"z=,z,","z=|z|",["z",null],["z=","z",null,"x"],["0","1","2","index","input","groups"],1,["z=","z","-"],10,true,true],["k=1","k","1","more"],0,"k=1 kk=22 z=",4,"kk=22",4,["a",0,1,"a",true,{"a":"a"}],["b-",1,3,"b",false,{"a":"b","b":"-"}],["c",3,4,"c",true,{"a":"c"}],0,["10","22"],[["a1","1"],["b2","2"]],2,[0,2]]"##;

/// What a match array is: `Array.isArray`, `length`, `groups`, `JSON.stringify`, spread, destructuring, a kept and changed one.
#[test]
fn a_match_is_an_array() {
    both("pt5-shape", "shape.ts", SHAPE, SHAPE_NODE);
}

const STOP: &str = r##"export function probe() {
  const out = [];
  const s = "a1b2c3d4e5";
  const it = s.matchAll(/[a-z](\d)/g);
  for (const m of it) { out.push(m[0]); break; }
  for (const m of it) { out.push(m[1], m.index); if (m.index > 3) break; }
  const [x] = it;
  out.push(x[0]);
  const [y = "none"] = it;
  out.push(y[0], [...it].length, it.next().done);
  const keys = new Map([["p", 1], ["q", 2], ["r", 3]]).keys();
  for (const k of keys) { out.push(k); break; }
  const [k2] = keys;
  out.push(k2, ...keys);
  const vals = [1, 2, 3, 4].values();
  for (const v of vals) { if (v === 2) break; }
  out.push(Array.from(vals));
  const m1 = new Map([["a", 1]]);
  for (const [k, v] of m1.entries()) { if (v < 4) m1.set(k + v, v + 1); out.push(k); }
  // two walks at once, and lastIndex of the source moved while one is open
  const re = /\d/g;
  re.lastIndex = 2;
  const p = s.matchAll(re);
  re.lastIndex = 9;
  const q = s.matchAll(re);
  out.push(p.next().value.index, q.next().value.index, p.next().value.index, q.next().done, re.lastIndex);
  // nested, recursion, one regex shared
  const shared = /(\w)(\d)/y;
  const walk = (t, n) => { const r = []; for (const m of t.matchAll(/\w\d/g)) r.push(m.index, n > 0 ? walk(m[0], n - 1) : m.input); return r; };
  out.push(walk("a1b2", 2));
  const a = shared.exec(s), b = shared.exec(s);
  out.push(a[0], a.index, b[0], b.index, shared.lastIndex, a === b);
  shared.lastIndex = 1;
  out.push(shared.exec(s), shared.lastIndex, shared.exec(s)[0], shared.test(s), shared.lastIndex);
  try { s.matchAll(/a/); } catch (e) { out.push(e.message); }
  const e = /x*/g; let n = 0;
  for (const m of "axxb".matchAll(e)) out.push([m[0], m.index, n++]);
  return JSON.stringify(out);
}
"##;
const STOP_NODE: &str = r##"["a1","2",2,"3",4,"d4","e5",0,true,"p","q","r",[3,4],"a","a1","a12","a123",3,9,5,true,9,[0,[0,[0,"a1"]],2,[0,[0,"b2"]]],"a1",0,"b2",2,4,false,null,0,"a1",true,4,"String.prototype.matchAll called with a non-global RegExp argument",["",0,0],["xx",1,1],["",3,2],["",4,3]]"##;

/// The premise of `_JsLiveIter.__iter__`: a loop or a pattern that stops early does not close these iterators. Two open walks,
/// a nested one, a shared sticky regex and empty matches.
#[test]
fn a_walk_left_early_goes_on() {
    both("pt5-stop", "stop.mjs", STOP, STOP_NODE);
}

/// Which sticky programs leave the engine: a pattern the fast path takes without the `y`. A forced engine keeps it.
#[test]
fn a_sticky_program_is_planned_once() {
    let out = dr_support::rt(
        r#"
for p, f in [("([a-z]+)=(\\d+); ", "y"), ("a", "gy"), ("a", "uy"), ("(?<k>a)", "y"), ("a", "dy"), ("a", "my")]:
    r = rt._js_regexp_new(p, f)
    before = r.program.step
    rt._js_m_exec(r, "")
    print(f, before, r.program.step is not None, r.program.engine is not None)
    held = r.program.step
    rt._js_m_test(r, "a")
    print(r.program.step is held)
print(rt._js_regexp_program("a", "y", True).step)
"#,
    )
    .unwrap_or_else(|stderr| panic!("python failed:\n{stderr}"));
    let row = |flags: &str, fast: &str| format!("{flags} False {fast} True\nTrue\n");
    let want = [
        ("y", "True"),
        ("gy", "True"),
        ("uy", "True"),
        ("y", "False"),
        ("dy", "False"),
        ("my", "False"),
    ];
    let want: String = want.iter().map(|(flags, fast)| row(flags, fast)).collect();
    assert_eq!(out, want + "None\n");
}

const READS_CHANGED: &str = r##"export function probe(): string {
  const out: any[] = [];
  for (const m of "a1b2c3d4".matchAll(/(\w)(\d)/g)) {
    const alias: any = m;
    if (m.index === 0) { alias.splice(0, 3); out.push(m[0] === undefined, m[1] === undefined, m.index, m.input, m.length); }
    else if (m.index === 2) { alias.pop(); alias.pop(); out.push(m[0], m[1] === undefined, m[2] === undefined, m.index); alias.push("x", 5); out.push(m[1], m[2], m.index + 1); }
    else if (m.index === 4) { alias.reverse(); out.push(m[0], m[1], m[2], m.index); while (alias.length) alias.shift(); out.push(m[0] === undefined, m.index, m.input); }
    else { alias.unshift(7); out.push(m[0], (m[0] as any) + 1, m[3], m.index); }
  }
  const re = /(\w)(\d)/y; let d: RegExpExecArray | null;
  while ((d = re.exec("a1b2")) !== null) { d.splice(0, d.index + 1); out.push(d[0], d[1] === undefined, d[2] === undefined, d.index); d.splice(0, 9); out.push(d[0] === undefined, d.index, d.input); }
  return JSON.stringify(out);
}
"##;
const READS_CHANGED_NODE: &str = r##"[true,true,0,"a1b2c3d4",0,"b2",true,true,2,"x",5,3,"3","c","c3",4,true,4,"a1b2c3d4",7,8,"4",6,"a",false,true,0,true,0,"a1b2",null,true,true,2,true,2,"a1b2"]"##;

/// J105-PT91. The premise of the bound and of `if m`: a match array the program shortened, emptied, turned round or gave a new head.
#[test]
fn a_changed_match_array_is_read_as_it_is() {
    both(
        "pt91-mutate",
        "mutate.ts",
        READS_CHANGED,
        READS_CHANGED_NODE,
    );
}

const READS_NULLISH: &str = r##"export function probe(): string {
  const out: any[] = []; const re = /(\w)(\d)?/g; let d: RegExpExecArray | null; let k = 0;
  while ((d = re.exec("a1bc2")) !== null) { out.push(d[0], d[2] === undefined, d.index); if (k++ === 1) { d = null as any; try { out.push(d![0]); } catch (e: any) { out.push(e.message); } try { out.push(d!.index); } catch (e: any) { out.push(e.message); } } }
  for (let m of "a1b2".matchAll(/(\w)(\d)/g)) { out.push(m[1], m.index); m = ["k", "l"] as any; out.push(m[1], m[2] === undefined, m.index === undefined); }
  let n: any = /a/.exec("ba"); const set = () => { n = { 0: "o", index: "s" }; };
  for (let i = 0; i < 2; i++) { out.push(n[0], n.index); set(); }
  let u: RegExpExecArray | undefined;
  for (let i = 0; i < 2; i++) { try { out.push(u![1]); } catch (e: any) { out.push(e.message); } try { out.push(u!.input); } catch (e: any) { out.push(e.message); } }
  return JSON.stringify(out);
}
"##;
const READS_NULLISH_NODE: &str = r##"["a1",false,0,"b",true,2,"Cannot read properties of null (reading '0')","Cannot read properties of null (reading 'index')","c2",false,3,"a",0,"l",true,true,"b",2,"l",true,true,"a",1,"o","s","Cannot read properties of undefined (reading '1')","Cannot read properties of undefined (reading 'input')","Cannot read properties of undefined (reading '1')","Cannot read properties of undefined (reading 'input')"]"##;

/// J105-PT91. The premise of the facts: the variable reassigned (in the loop, by a closure, to an array, an object, `null`) or never assigned.
#[test]
fn a_reassigned_variable_is_no_match() {
    both(
        "pt91-reassign",
        "reassign.ts",
        READS_NULLISH,
        READS_NULLISH_NODE,
    );
}

const READS_CLAIMED: &str = r##"function rd(m: RegExpExecArray): any { const out: any[] = []; for (let i = 0; i < 2; i++) { try { out.push(m[0] === undefined, String(m[1]), m[2] ?? "u", m.index, m.input); } catch (e: any) { out.push(e.name + e.message); } } return out; }
export function probe(): string {
  const plain: any = ["p", "q"]; const bare: any = { 0: "z", 1: "y", index: 4, input: "i" }; const str: any = "xyz";
  const holes: any = new Array(3); holes[1] = 7;
  const idx: any = { index: 1.5 };
  const g: any = { get index() { return 9; }, get 0() { return "g0"; }, 1: 2 };
  const out: any[] = [rd(plain), rd(bare), rd(str), rd(holes), rd(idx), rd(g), rd(null as any), rd(undefined as any), rd(5 as any)];
  return JSON.stringify(out);
}
"##;
const READS_CLAIMED_NODE: &str = r##"[[false,"q","u",null,null,false,"q","u",null,null],[false,"y","u",4,"i",false,"y","u",4,"i"],[false,"y","z",null,null,false,"y","z",null,null],[true,"7","u",null,null,true,"7","u",null,null],[true,"undefined","u",1.5,null,true,"undefined","u",1.5,null],[false,"2","u",9,null,false,"2","u",9,null],["TypeErrorCannot read properties of null (reading '0')","TypeErrorCannot read properties of null (reading '0')"],["TypeErrorCannot read properties of undefined (reading '0')","TypeErrorCannot read properties of undefined (reading '0')"],[true,"undefined","u",null,null,true,"undefined","u",null,null]]"##;

/// J105-PT91. A `RegExpExecArray` that is only declared: an array, an object with getters, a string, an array with holes, `null`, a number.
#[test]
fn a_declared_match_is_tested() {
    both(
        "pt91-subclass",
        "claimed.ts",
        READS_CLAIMED,
        READS_CLAIMED_NODE,
    );
}

const READS_SHADOWED: &str = r##"class type { v = 1; } class list { v = 2; }
function isinstance(a: any, b: any) { return "mine" + a + b; }
export function len(x: any) { return "len" + x; }
export function probe(): string {
  const out: any[] = [new type().v, new list().v, isinstance(1, 2), len(3)];
  const re = /(\w)/y; let m: RegExpExecArray | null;
  while ((m = re.exec("ab")) !== null) out.push(m[0], m[1], m[4] === undefined, m.index, m.input);
  for (const m of "ab".matchAll(/(\w)/g)) out.push(m[1], m.index);
  return JSON.stringify(out);
}
"##;
const READS_SHADOWED_NODE: &str =
    r##"[1,2,"mine12","len3","a","a",true,0,"ab","b","b",true,1,"ab","a",0,"b",1]"##;

/// J105-PT91. The program's own `type`, `list`, `isinstance` and `len` are not the ones a read asks.
#[test]
fn the_tests_of_a_read_are_pythons_own() {
    both(
        "pt91-shadowmod",
        "shadowed.ts",
        READS_SHADOWED,
        READS_SHADOWED_NODE,
    );
}

/// J105-PT91: which read a site gets: proven by `exec` or `matchAll`, declared by TypeScript (in a loop), or neither.
#[test]
fn a_match_is_read_without_a_call() {
    let source = r#"export function f(s: string, x: any): unknown[] {
  const out: unknown[] = [];
  for (const m of s.matchAll(/(a)/g)) out.push(m[0], m[1], m.index);
  const one = /a(b)/.exec(s);
  if (one !== null) out.push(one[0], one[1], one.input);
  const re = /a/y;
  let d: RegExpExecArray | null;
  while ((d = re.exec(s)) !== null) out.push(d[0], d[1], d.index);
  for (let i = 0; i < 2; i++) out.push(x[1], x.index);
  return out;
}
"#;
    let modules =
        crabpot::compile_modules(&[("src/reads.ts", source)], &b3_support::options()).unwrap();
    let text = &modules[0].code;
    for read in [
        "(m[0] if m else _js_get(m, 0))",
        "(m[1] if m and 1 < len(m) else _js_get(m, 1))",
        "(m.index if m else _js_get(m, \"index\"))",
        "(one[0] if one else _js_get(one, 0))",
        "(one[1] if one and 1 < len(one) else _js_get(one, 1))",
        "(one.input if one else _js_get(one, \"input\"))",
        "(d[0] if isinstance(d, list) and d else _js_get(d, 0))",
        "(d[1] if isinstance(d, list) and 1 < len(d) else _js_get(d, 1))",
        "(d.index if type(d) is _JsMatchArray else _js_get(d, \"index\"))",
        "(x[1] if type(x) is list and 1 < len(x) else _js_get(x, 1))",
    ] {
        assert!(text.contains(read), "no {read} in\n{text}");
    }
    assert!(
        !text.contains("x.index"),
        "an undeclared receiver is read by the helper"
    );
}
