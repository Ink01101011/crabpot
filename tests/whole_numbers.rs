//! J105-PT98: a whole number made by counting is Python's own (`types::Fact::count`), and answers what Node does.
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

const COUNTERS: &str = r##"const out: string[] = [];
const say = (...xs: unknown[]): void => { out.push(xs.map((x) => (Object.is(x, -0) ? '-0' : String(x))).join(' ')); };
function double(k: number): void { let a = 1; let n = 0; while (n < 60) { a = a + a; n += 1; if (n > 50) say(n, a, a + 1, a - 1, a === a + 1); } }
function lens(): void { const s = 'x'.repeat(1 << 20); let at = s.length; for (let k = 0; k < 40; k++) { at = at + at; } say(at, at + 1, at === at + 1, at % 1000); }
function sumLens(): void { let at = 4503599627370000; const s = 'abc'; let k = 0; while (k < 3) { at = at + s.length + 4503599627370000; k++; } say(at, at + 1); }
function high(): void { let n = 9007199254740990; let k = 0; for (;;) { n += 1; k += 1; if (k > 5) break; } say(n, n === n + 1); let m = 4503599627370496; m++; m++; say(m, m + m, m + m + 1); let q = 2147483648; q += 16; q += 17; q = q - 1; say(q, q + q); }
function closure(): void { let n = 0; const f = (): void => { n = 0.5; }; n += 1; say(n); f(); n += 1; say(n, n < 2, n === 1.5); n++; say(n); }
function closure2(): void { let n: any = 0; const f = (): void => { n = 'a'; }; n += 1; f(); n += 1; say(n); }
function caught(): void { let n = 0; try { n += 1; throw new Error('x'); } catch { n = NaN; } n += 1; say(n, n === n, n < 1, n > 1); let m: any = 1; try { m++; JSON.parse('{'); } catch (e) { m = -0; } say(m, m - 0, 1 / m); }
function zero(): void { let n = 0; n = n * -1; say(n, n - 0, n + 0); let z = 0; z = -z; say(z, z - 0, z - 1); let y = 1; y -= 1; say(y, -y, 0 - y, y * -1); y--; y++; say(y, 1 / y); }
function frac(): void { let i = 0; while (i < 2) { i += 0.5; } say(i, i === 2, i / 4); let j = 3; j /= 2; j += 1; say(j); let k = 2; k **= 0.5; k += 1; say(k.toFixed(4)); }
function destr(): void { let n: any = 0; [n] = ['q']; n += 1; say(n); let m: any = 1; ({ m } = { m: 2.5 }); m++; say(m); let o: any = 1; for (o of [1.5, 'z', null]) { o += 1; say(o); } let p: any = 0; for (p in { a1: 1 }) { p += 1; say(p); } }
function logic(): void { let n: any = 0; n ||= 'w'; n += 1; say(n); let m: any = null; m ??= 2; m += 1; say(m); let k: any = 1; k &&= 1.25; k++; say(k); }
function hoist(): void { say(typeof v, v + 1); var v: any = 0; v++; say(v); if (v) { var w: any = 1; } w += 1; say(w); }
function index(): void { const xs = [10, 20, 30]; let i = xs.length; while (i >= 0) { i -= 1; say(i, xs[i]); if (i < -1) break; } let j = 0; while (j < 5) { say(xs[j]); j += 1; } let r = 0; r--; say(xs[r], 'abc'[r], 'abc'.charAt(r), 'abc'.charCodeAt(r), 'abc'.at(r)); }
function twins(): void { let n = 0; n++; { let n: any = 'a'; n += 1; say(n); } { const n: any = 1.5; say(n + 1); } for (let n = 0.5; n < 2; n++) say(n); say(n + 1); }
function rec(n: number): number { let k = 1; k += 1; if (n === 0) return k; const r = rec(n - 1); return r + r; }
function text(): void { let n = 1; n += 1; say(n + '', '' + n, `${n}`, n + 'x', JSON.stringify([n, -n]), String(n - 3), (n - 2).toString(2), Object.is(n - 2, 0)); }
function sw(s: any): void { let n: any = 0; switch (s) { case 1: n = 'one'; break; case 2: n++; break; default: n -= 1; } n += 1; say(n); }
function neg(): void { let n = -1; for (const c of 'abc') { n += 1; say(c, n); } n = n - -16; say(n); n = -3 + n; say(n, 5 - n); }
function tail(s: string): number { let e = s.length; while (e > 0 && s.charCodeAt(e - 1) === 32) e -= 1; return e; }
function post(): void { let i = 0; const xs = ['a', 'b', 'c']; const got: string[] = []; while (i < xs.length) got.push(xs[i++]!); say(got.join(), i, i-- - --i, ++i + i++); }
function shadow(len: number, type: string, int: number): string { let n = 0; for (;;) { n += 1; if (n === len) break; } const range = [1]; return type + n + int + range.length; }
function def(n = 0): number { n += 1; return n; }
function opt(n: any): any { n += 1; return n; }
function gen(): void { function* g(): Generator<number> { let i = 0; while (i < 3) { yield i; i += 1; } } say([...g()].join());  }
let top: any = 0; function bump(): void { top += 1; } function spoil(): void { top = 'T'; }
bump(); bump(); say(top); spoil(); bump(); say(top);
double(1); lens(); sumLens(); high(); closure(); closure2(); caught(); zero(); frac(); destr(); logic(); hoist(); index(); twins(); say(rec(60), rec(60) + 1); text(); sw(1); sw(2); sw(3); neg();
say(tail('ab  '), tail(''), tail('   '), tail('\u{1f600} '), tail('é ')); post(); say(shadow(3, 'str', 7), def(), def(1.5), def('s' as never), opt(null), opt(undefined), opt('1'), opt(true), opt([1])); gen();
export function probe(): string { return out.join('\n'); }
"##;
const COUNTERS_NODE: &str = r##"2
T1
51 2251799813685248 2251799813685249 2251799813685247 false
52 4503599627370496 4503599627370497 4503599627370495 false
53 9007199254740992 9007199254740992 9007199254740991 true
54 18014398509481984 18014398509481984 18014398509481984 true
55 36028797018963970 36028797018963970 36028797018963970 true
56 72057594037927940 72057594037927940 72057594037927940 true
57 144115188075855870 144115188075855870 144115188075855870 true
58 288230376151711740 288230376151711740 288230376151711740 true
59 576460752303423500 576460752303423500 576460752303423500 true
60 1152921504606847000 1152921504606847000 1152921504606847000 true
1152921504606847000 1152921504606847000 true 976
18014398509480008 18014398509480008
9007199254740992 true
4503599627370498 9007199254740996 9007199254740996
2147483680 4294967360
1
1.5 true true
2.5
a1
NaN false false false
-0 -0 -Infinity
-0 -0 0
-0 -0 -1
0 -0 0 -0
0 Infinity
2 true 0.5
2.5
2.4142
q1
3.5
2.5
z1
1
a11
w1
3
2.25
undefined NaN
1
2
2 30
1 20
0 10
-1 undefined
10
20
30
undefined
undefined
undefined undefined  NaN c
a1
2.5
0.5
1.5
2
2305843009213694000 2305843009213694000
2 2 2 2x [2,-2] -1 0 true
one1
2
0
a 0
b 1
c 2
18
15 -10
2 0 0 2 1
a,b,c 3 2 4
str371 1 2.5 s1 1 NaN 11 2 11
0,1,2"##;

/// Sums that double past 2^53, a counter at the edge, `-0`, a fraction, and writes a counter does not see coming: from a
/// closure, a `catch`, a pattern, a `for` head, a logical assignment, a hoisted `var`, another call.
#[test]
fn a_counter_answers_as_node() {
    both("pt98-counters", COUNTERS, COUNTERS_NODE);
}

/// Which numbers are counted: every write is a small literal, a length, or a step of at most `COUNT_STEP`.
#[test]
fn only_a_counted_number_is_added_plainly() {
    let text = compiled(
        r#"export function f(s: string, x: number): unknown[] {
  let i = 0; while (i < s.length) i += 1;
  let e = s.length; for (;;) { e -= 16; if (e < 0) break; }
  let wide = 0; while (wide < 9) wide += 17;
  let big = 2147483649; while (big < x) big += 1;
  let odd = 2147483649; while (odd < x) odd++;
  let twice = 1; while (twice < x) twice = twice + twice;
  let spoiled = 0; const spoil = () => { spoiled = x; }; spoil(); spoiled += 1;
  let caught = 0; try { caught += 1; } catch { caught = NaN; } caught += 1;
  let kept = 0; const keep = () => { kept -= 1; }; keep(); kept += 1;
  return [i, e, wide, big, odd, twice, spoiled, caught, kept];
}
"#,
    );
    for plain in [
        "i = i + 1\n",
        "e = e - 16\n",
        "kept = kept + 1\n",
        "kept = kept - 1\n",
    ] {
        assert!(text.contains(plain), "no {plain} in\n{text}");
    }
    for name in [
        "wide = wide + 17",
        "big = big + 1",
        "odd = odd + 1",
        "twice = twice + twice",
        "spoiled = spoiled + 1",
        "caught = caught + 1",
    ] {
        assert!(
            !text.contains(&format!("{name}\n")),
            "{name} is not rounded in\n{text}"
        );
    }
}
