//! J105-PT98: a constant pattern asked where it stands (`src/lower/regex_direct.rs`) answers what Node does.
//! Each `*_NODE` is what Node v26.13.0 answered for the probe above it, recorded once.
mod b3_support;

/// In both layouts: the runtime inside the module, and the shipped split one.
fn both(name: &str, text: &str, node: &str) {
    let node = format!("{node}\n"); // `print` ends the line
    let sources = [("src/probe.ts", text)];
    let inlined = b3_support::try_run_inlined(name, &sources, "probe");
    assert_eq!(inlined.as_deref(), Ok(node.as_str()), "inlined");
    let split = b3_support::try_run_split(name, &sources, "probe");
    assert_eq!(split.as_deref(), Ok(node.as_str()), "split");
}

fn compiled(source: &str) -> String {
    let modules =
        crabpot::compile_modules(&[("src/probe.ts", source)], &b3_support::options()).unwrap();
    modules[0].code.clone()
}

const GROUPS: &str = r##"const out: string[] = [];
const log = (...xs: unknown[]): void => { out.push(xs.map(String).join(' ')); };
const P = /^(a)(b)?(c+)?/;
function use(x: unknown): string { return JSON.stringify(x) + String(x); }
function f1(s: string): string { const m = P.exec(s); if (m === null) return 'null'; return String(m[1]) + '|' + String(m[2]) + '|' + String(m[3]) + '|' + String(m[9]) + (m[2] === undefined) + (m[1] === 'a'); }
function f2(s: string): string { const m = P.exec(s); return !m ? 'none' : m[0] + m[0].length; }
function f3(s: string): string { const m = P.exec(s); return use(m); }
function f4(s: string): string { const m = P.exec(s); return m ? m.index + m.input + m.length : 'x'; }
function f5(s: string): string { const m = P.exec(s); const g = () => (m ? m[1] + m[0] : 'z'); return g() + g(); }
function f6(s: string): string { const m = P.exec(s) ?? ['q', 'r']; return m[0] + m[1]; }
function f7(s: string): string { const m = P.exec(s); const n = m || ['k']; return n[0]! + use(n); }
function f8(s: string): string { const m = P.exec(s); return typeof m + (m && m[1]) + (m == null) + (m?.[2]) + Array.isArray(m); }
function f9(s: string): string { let out = ''; for (const c of s) { const m = P.exec(c); if (m) out += m[1]; else { const m = ['L', 'R']; out += m[1]; } } return out; }
function g1(s: string): string { const m = P.exec(s); if (m) { const [a, b] = m; return a + String(b); } return '-'; }
function g2(s: string): string { const m = P.exec(s); return m ? `${m[1]}${m[3]}` + (m[3] || 'dflt') + [...m].length : '-'; }
function g3(s: string): string { const m = P.exec(s); return m![1]!.length + ''; }
function g4(s: string): string { const m = P.exec(s); const h = P.exec(m ? m[1]! : 'zz'); return (h !== null && m !== null && h[0] === m[1]) + ''; }
function rec(s: string, n: number): string { const m = P.exec(s); if (n === 0) return '.'; const r = rec(s.slice(1), n - 1); return r + (m ? m[0] : '_'); }
for (const s of ['ab', 'a', 'abccc', 'acc', 'zz', '', 'a\u{1f600}', 'ab\ud83d', 'aé', 'ab\n', '\u{1f600}a'])
  for (const f of [f1, f2, f3, f4, f5, f6, f7, f8, f9, g1, g2, g3, g4])
    try { log(f.name, JSON.stringify(s), f(s)); } catch (e) { log(f.name, (e as Error).name); }
log(rec('abacab', 5));
export function probe(): string { return JSON.stringify(out, null, 1); }
"##;
const GROUPS_NODE: &str = r##"[
 "f1 \"ab\" a|b|undefined|undefinedfalsetrue",
 "f2 \"ab\" ab2",
 "f3 \"ab\" [\"ab\",\"a\",\"b\",null]ab,a,b,",
 "f4 \"ab\" 0ab4",
 "f5 \"ab\" aabaab",
 "f6 \"ab\" aba",
 "f7 \"ab\" ab[\"ab\",\"a\",\"b\",null]ab,a,b,",
 "f8 \"ab\" objectafalsebtrue",
 "f9 \"ab\" aR",
 "g1 \"ab\" aba",
 "g2 \"ab\" aundefineddflt4",
 "g3 \"ab\" 1",
 "g4 \"ab\" true",
 "f1 \"a\" a|undefined|undefined|undefinedtruetrue",
 "f2 \"a\" a1",
 "f3 \"a\" [\"a\",\"a\",null,null]a,a,,",
 "f4 \"a\" 0a4",
 "f5 \"a\" aaaa",
 "f6 \"a\" aa",
 "f7 \"a\" a[\"a\",\"a\",null,null]a,a,,",
 "f8 \"a\" objectafalseundefinedtrue",
 "f9 \"a\" a",
 "g1 \"a\" aa",
 "g2 \"a\" aundefineddflt4",
 "g3 \"a\" 1",
 "g4 \"a\" true",
 "f1 \"abccc\" a|b|ccc|undefinedfalsetrue",
 "f2 \"abccc\" abccc5",
 "f3 \"abccc\" [\"abccc\",\"a\",\"b\",\"ccc\"]abccc,a,b,ccc",
 "f4 \"abccc\" 0abccc4",
 "f5 \"abccc\" aabcccaabccc",
 "f6 \"abccc\" abccca",
 "f7 \"abccc\" abccc[\"abccc\",\"a\",\"b\",\"ccc\"]abccc,a,b,ccc",
 "f8 \"abccc\" objectafalsebtrue",
 "f9 \"abccc\" aRRRR",
 "g1 \"abccc\" abccca",
 "g2 \"abccc\" acccccc4",
 "g3 \"abccc\" 1",
 "g4 \"abccc\" true",
 "f1 \"acc\" a|undefined|cc|undefinedtruetrue",
 "f2 \"acc\" acc3",
 "f3 \"acc\" [\"acc\",\"a\",null,\"cc\"]acc,a,,cc",
 "f4 \"acc\" 0acc4",
 "f5 \"acc\" aaccaacc",
 "f6 \"acc\" acca",
 "f7 \"acc\" acc[\"acc\",\"a\",null,\"cc\"]acc,a,,cc",
 "f8 \"acc\" objectafalseundefinedtrue",
 "f9 \"acc\" aRR",
 "g1 \"acc\" acca",
 "g2 \"acc\" acccc4",
 "g3 \"acc\" 1",
 "g4 \"acc\" true",
 "f1 \"zz\" null",
 "f2 \"zz\" none",
 "f3 \"zz\" nullnull",
 "f4 \"zz\" x",
 "f5 \"zz\" zz",
 "f6 \"zz\" qr",
 "f7 \"zz\" k[\"k\"]k",
 "f8 \"zz\" objectnulltrueundefinedfalse",
 "f9 \"zz\" RR",
 "g1 \"zz\" -",
 "g2 \"zz\" -",
 "g3 TypeError",
 "g4 \"zz\" false",
 "f1 \"\" null",
 "f2 \"\" none",
 "f3 \"\" nullnull",
 "f4 \"\" x",
 "f5 \"\" zz",
 "f6 \"\" qr",
 "f7 \"\" k[\"k\"]k",
 "f8 \"\" objectnulltrueundefinedfalse",
 "f9 \"\" ",
 "g1 \"\" -",
 "g2 \"\" -",
 "g3 TypeError",
 "g4 \"\" false",
 "f1 \"a😀\" a|undefined|undefined|undefinedtruetrue",
 "f2 \"a😀\" a1",
 "f3 \"a😀\" [\"a\",\"a\",null,null]a,a,,",
 "f4 \"a😀\" 0a😀4",
 "f5 \"a😀\" aaaa",
 "f6 \"a😀\" aa",
 "f7 \"a😀\" a[\"a\",\"a\",null,null]a,a,,",
 "f8 \"a😀\" objectafalseundefinedtrue",
 "f9 \"a😀\" aR",
 "g1 \"a😀\" aa",
 "g2 \"a😀\" aundefineddflt4",
 "g3 \"a😀\" 1",
 "g4 \"a😀\" true",
 "f1 \"ab\\ud83d\" a|b|undefined|undefinedfalsetrue",
 "f2 \"ab\\ud83d\" ab2",
 "f3 \"ab\\ud83d\" [\"ab\",\"a\",\"b\",null]ab,a,b,",
 "f4 \"ab\\ud83d\" 0ab\ud83d4",
 "f5 \"ab\\ud83d\" aabaab",
 "f6 \"ab\\ud83d\" aba",
 "f7 \"ab\\ud83d\" ab[\"ab\",\"a\",\"b\",null]ab,a,b,",
 "f8 \"ab\\ud83d\" objectafalsebtrue",
 "f9 \"ab\\ud83d\" aRR",
 "g1 \"ab\\ud83d\" aba",
 "g2 \"ab\\ud83d\" aundefineddflt4",
 "g3 \"ab\\ud83d\" 1",
 "g4 \"ab\\ud83d\" true",
 "f1 \"aé\" a|undefined|undefined|undefinedtruetrue",
 "f2 \"aé\" a1",
 "f3 \"aé\" [\"a\",\"a\",null,null]a,a,,",
 "f4 \"aé\" 0aé4",
 "f5 \"aé\" aaaa",
 "f6 \"aé\" aa",
 "f7 \"aé\" a[\"a\",\"a\",null,null]a,a,,",
 "f8 \"aé\" objectafalseundefinedtrue",
 "f9 \"aé\" aR",
 "g1 \"aé\" aa",
 "g2 \"aé\" aundefineddflt4",
 "g3 \"aé\" 1",
 "g4 \"aé\" true",
 "f1 \"ab\\n\" a|b|undefined|undefinedfalsetrue",
 "f2 \"ab\\n\" ab2",
 "f3 \"ab\\n\" [\"ab\",\"a\",\"b\",null]ab,a,b,",
 "f4 \"ab\\n\" 0ab\n4",
 "f5 \"ab\\n\" aabaab",
 "f6 \"ab\\n\" aba",
 "f7 \"ab\\n\" ab[\"ab\",\"a\",\"b\",null]ab,a,b,",
 "f8 \"ab\\n\" objectafalsebtrue",
 "f9 \"ab\\n\" aRR",
 "g1 \"ab\\n\" aba",
 "g2 \"ab\\n\" aundefineddflt4",
 "g3 \"ab\\n\" 1",
 "g4 \"ab\\n\" true",
 "f1 \"😀a\" null",
 "f2 \"😀a\" none",
 "f3 \"😀a\" nullnull",
 "f4 \"😀a\" x",
 "f5 \"😀a\" zz",
 "f6 \"😀a\" qr",
 "f7 \"😀a\" k[\"k\"]k",
 "f8 \"😀a\" objectnulltrueundefinedfalse",
 "f9 \"😀a\" Ra",
 "g1 \"😀a\" -",
 "g2 \"😀a\" -",
 "g3 TypeError",
 "g4 \"😀a\" false",
 ".ab_ac_ab"
]"##;

const READS: &str = r##"const out: string[] = [];
const log = (...xs: unknown[]): void => { out.push(xs.map(String).join(' ')); };
const P = /(a)(b)?/; const G = /(a)(b)?/g; const E = /[^](q)?/;
function a(s: string): unknown { const m = P.exec(s); return m?.[1]; }
function b(s: string): unknown { const m = P.exec(s); return m?.index; }
function c(s: string): unknown { const m = P.exec(s); return m?.groups; }
function d(s: string): unknown { const m = P.exec(s); return (m && m.index) as any; }
function e(s: string): unknown { const m = P.exec(s); let out = ''; for (let i = 0; m && i < 3; i++) out += m[i]; return out; }
function f(s: string): unknown { const m = P.exec(s)!; return () => m[1]; }
function g(s: string): unknown { const m = P.exec(s) as RegExpExecArray; const { index } = m; return index + m[0]; }
function h(s: string): unknown { const m = P.exec(s), n = E.exec(s); return [m && m[1], n && n[0], n && n[1]].map(String).join(); }
function i(s: string): unknown { const m = P.exec(s); return m === null ? 1 : m[1]!.toUpperCase() + (m[2] ?? 'none') + m[1]!.length; }
function j(s: string): unknown { const r: string[] = []; while (true) { const m = G.exec(s); if (!m) break; r.push(m[1] + String(m[2])); } return r.join(); }
function k(s: string): unknown { const m = P.exec(s); const mm = m; return mm ? mm.index : -1; }
function l(s: string): unknown { const m = P.exec(s); return `${m}` + m + (m == undefined); }
function n(s: string): unknown { const f = (t: string) => { const m = P.exec(t); return m ? m[2] : 'no'; }; return [f(s), f(s + 'ab')].map(String).join(); }
function o(s: string): unknown { return ['ab', s].map((t) => { const m = P.exec(t); return m !== null && m[1] === 'a'; }).join(); }
for (const q of [a, b, c, d, e, f, g, h, i, j, k, l, n, o]) for (const s of ['ab', 'xa', 'q', '\u{1f600}', '\u{1f600}ab', '']) { try { const v = q(s); log(q.name, String(typeof v === 'function' ? (v as any)() : v)); } catch (x) { log(q.name, (x as Error).name, (x as Error).message); } }
export function probe(): string { return JSON.stringify(out, null, 1); }
"##;
const READS_NODE: &str = r##"[
 "a a",
 "a a",
 "a undefined",
 "a undefined",
 "a a",
 "a undefined",
 "b 0",
 "b 1",
 "b undefined",
 "b undefined",
 "b 2",
 "b undefined",
 "c undefined",
 "c undefined",
 "c undefined",
 "c undefined",
 "c undefined",
 "c undefined",
 "d 0",
 "d 1",
 "d null",
 "d null",
 "d 2",
 "d null",
 "e abab",
 "e aaundefined",
 "e ",
 "e ",
 "e abab",
 "e ",
 "f a",
 "f a",
 "f TypeError Cannot read properties of null (reading '1')",
 "f TypeError Cannot read properties of null (reading '1')",
 "f a",
 "f TypeError Cannot read properties of null (reading '1')",
 "g 0ab",
 "g 1a",
 "g TypeError Cannot destructure property 'index' of 'm' as it is null.",
 "g TypeError Cannot destructure property 'index' of 'm' as it is null.",
 "g 2ab",
 "g TypeError Cannot destructure property 'index' of 'm' as it is null.",
 "h a,a,undefined",
 "h a,x,undefined",
 "h null,q,undefined",
 "h null,\ud83d,undefined",
 "h a,\ud83d,undefined",
 "h null,null,null",
 "i Ab1",
 "i Anone1",
 "i 1",
 "i 1",
 "i Ab1",
 "i 1",
 "j ab",
 "j aundefined",
 "j ",
 "j ",
 "j ab",
 "j ",
 "k 0",
 "k 1",
 "k -1",
 "k -1",
 "k 2",
 "k -1",
 "l ab,a,bab,a,bfalse",
 "l a,a,a,a,false",
 "l nullnulltrue",
 "l nullnulltrue",
 "l ab,a,bab,a,bfalse",
 "l nullnulltrue",
 "n b,b",
 "n undefined,undefined",
 "n no,b",
 "n no,b",
 "n b,b",
 "n no,b",
 "o true,true",
 "o true,true",
 "o true,false",
 "o true,false",
 "o true,true",
 "o true,false"
]"##;

const SHADOWED: &str = r##"const out: string[] = [];
const log = (...xs: unknown[]): void => { out.push(xs.map(String).join(' ')); };
const P = /a(b)?/;
function loc(s: string): unknown { const P = /zz/; return P.test(s); }
function loc2(s: string): unknown { const P = /(z)z/g; const m = P.exec(s); return [P.test(s), m ? m[1] : 0, P.lastIndex].join(); }
function cat(s: string): unknown { try { throw /q/; } catch (P: any) { return P.test(s); } }
function inner(s: string): unknown { { const P = /^s/; if (P.test(s)) return 'in'; } return P.test(s); }
const self = function P(s: string): unknown { return typeof P + s; };
function cl(): unknown { const f = (P: RegExp, s: string) => P.test(s); return f(/k/, 'k'); }
function str(P: string, s: string): unknown { return s.match(P); }
for (const s of ['ab', 's', 'zz', 'q', 'a']) log(loc(s), loc2(s), cat(s), inner(s), self(s), P.test(s), String(str(s, s)));
log(cl());
export function probe(): string { return JSON.stringify(out, null, 1); }
"##;
const SHADOWED_NODE: &str = r##"[
 "false false,0,0 false true functionab true ab",
 "false false,0,0 false in functions false s",
 "true false,z,0 false false functionzz false zz",
 "false false,0,0 true false functionq false q",
 "false false,0,0 false true functiona true a",
 "true"
]"##;

const LAST_INDEX: &str = r##"const out: string[] = [];
const log = (...xs: unknown[]): void => { out.push(xs.map(String).join(' ')); };
const P = /a(b)?/; function t(s: string): boolean { return P.test(s); } function x(s: string): unknown { const m = P.exec(s); return m ? m[1] : m; } const run = (): void => { log(t("ab"), t("q"), x("ab"), x("a"), x("q")); };
P.lastIndex = 3; run(); log(P.lastIndex);
run();
export function probe(): string { return JSON.stringify(out, null, 1); }
"##;
const LAST_INDEX_NODE: &str = r##"[
 "true false b undefined null",
 "3",
 "true false b undefined null"
]"##;

const ENGINE: &str = r##"const out: string[] = [];
const Look = /(?<=(a))b/; const Back = /(.)\1/; const Fold = /k/iu; const Astral = /^.$/u; const Half = /^.$/; const Dot = /^(.)/; const Many = /(?:a|\ud83d)/g;
const show = (m: unknown): string => JSON.stringify(m);
function look(s: string): string { const m = Look.exec(s); return Look.test(s) + (m ? String(m[1]) : 'none'); }
function back(s: string): string { const m = Back.exec(s); return Back.test(s) + (m ? show(m[1]) : 'none'); }
function rest(s: string): string { const m = Dot.exec(s); return [Fold.test(s), Astral.test(s), Half.test(s), m ? show(m[1]) : 'none'].join(); }
function many(s: string): string { Many.lastIndex = 1; const m = s.match(Many); return show(m) + Many.lastIndex; }
for (const s of ['ab', 'b', 'xx', '\u212a', '\u{1f600}', '\u{1f600}\u{1f600}', 'é', '\ud83d', '', 'a a', '\n'])
  out.push([look(s), back(s), rest(s), many(s)].join(' '));
export function probe(): string { return out.join('\n'); }
"##;
const ENGINE_NODE: &str = r##"truea falsenone false,false,false,"a" ["a"]0
falsenone falsenone false,true,true,"b" null0
falsenone true"x" false,false,false,"x" null0
falsenone falsenone true,true,true,"K" null0
falsenone falsenone false,true,false,"\ud83d" ["\ud83d"]0
falsenone falsenone false,false,false,"\ud83d" ["\ud83d","\ud83d"]0
falsenone falsenone false,true,true,"é" null0
falsenone falsenone false,true,true,"\ud83d" ["\ud83d"]0
falsenone falsenone false,false,false,none null0
falsenone falsenone false,false,false,"a" ["a","a"]0
falsenone falsenone false,false,false,none null0"##;

const EXPORTED: &str = r##"const out: string[] = [];
const log = (...xs: unknown[]): void => { out.push(xs.map(String).join(' ')); };
export const P = /a(b)?/;
function loc(s: string): unknown { const P = /zz/g; return [P.test(s), P.lastIndex, P.test(s)].join(); }
function loc2(s: string): unknown { let P = /(z)z/g; const m = P.exec(s); P = /q/g; return [P.test(s), m === null ? 0 : m[1], P.lastIndex].join(); }
function arg(P: RegExp, s: string): unknown { if (typeof s !== "string") return 0; const m = P.exec(s); return [P.test(s), P.lastIndex, m === null ? 0 : m[1]].join(); }
for (const s of ['ab', 'zzzz', 'zzq', 'q', 'a']) log(loc(s), loc2(s), arg(/z/g, s), P.test(s));
export function probe(): string { return JSON.stringify(out, null, 1); }
"##;
const EXPORTED_NODE: &str = r##"[
 "false,0,false false,0,0 false,0,0 true",
 "true,2,true false,z,0 true,2, false",
 "true,2,false true,z,3 true,2, false",
 "false,0,false true,0,1 false,0,0 false",
 "false,0,false false,0,0 false,0,0 true"
]"##;

/// Every way a match is read, on ASCII, accented, astral and half-character subjects.
#[test]
fn a_constant_pattern_answers_as_node() {
    both("pt98-groups", GROUPS, GROUPS_NODE);
    both("pt98-reads", READS, READS_NODE);
}

/// Patterns `re` cannot run (the runtime's engine), folding, a dot on half a character; `match` starts `lastIndex` at 0.
#[test]
fn a_pattern_of_the_engine_answers_as_node() {
    both("pt98-engine", ENGINE, ENGINE_NODE);
}

/// A name that hides the constant, and a `lastIndex` a pattern without `g` and `y` keeps and does not obey.
#[test]
fn a_hidden_name_and_a_written_last_index_answer_as_node() {
    both("pt98-shadowed", SHADOWED, SHADOWED_NODE);
    both("pt98-exported", EXPORTED, EXPORTED_NODE);
    both("pt98-lastindex", LAST_INDEX, LAST_INDEX_NODE);
}

/// Which calls are direct.
#[test]
fn only_a_constant_pattern_on_a_string_is_asked_directly() {
    let text = compiled(
        r#"const P = /a(b)/; const G = /a/g; const Y = /a/y; let L = /a/; export const H = /a/;
export function direct(s: string): unknown[] {
  if (typeof s !== "string") return [];
  const m = P.exec(s);
  return [P.test(s), m === null ? 0 : m[1], s.match(G)];
}
export function general(s: string, u: any): unknown[] {
  if (typeof s === "string") hidden(/b/, s);
  if (typeof s !== "string") return [];
  const whole = P.exec(s);
  return [G.test(s), Y.test(s), L.test(s), P.test(u), u.match(G), whole, P.exec(s)];
}
function hidden(H: RegExp, s: string): boolean {
  return typeof s === "string" && H.test(s);
}
"#,
    );
    let (direct, general) = text.split_once("def general").unwrap();
    for call in [
        "(_P.program.quick.search(s if s.isascii() else _js_code_units(s)) is not None if _P.program.quick else _js_m_test(_P, s))",
        ":= _P.program.quick.search(s)) else None) if _P.program.quick and s.isascii() else _js_m_exec(_P, s)",
        "_js_regexp_matches(_G, s)",
    ] {
        assert!(direct.contains(call), "no {call} in\n{direct}");
    }
    assert!(
        !general.contains(".quick") && !general.contains("_js_regexp_matches("),
        "a general call is direct in\n{general}"
    );
}
