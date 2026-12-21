//! J105-VRX (VRR m1): a spread argument into a VR dictionary row is refused as a builtin call
//! (`no dictionary row's guard holds here`, classes C12), never as `unsupported spread argument` (class C14,
//! which the corpus gate does not allow). Each row says `when = { spread = false }`.
//! The first element of a pair names the row; the second is the one site that spreads into it.

const SITES: &[(&str, &str)] = &[
    (
        "method.fill",
        "const x: number[] = [1, 2]; return x.fill(...a);",
    ),
    ("global.Uint8Array.new", "return new Uint8Array(...a);"),
    ("global.Uint32Array.new", "return new Uint32Array(...a);"),
    ("uint8array.from", "return Uint8Array.from(...a);"),
    ("uint32array.from", "return Uint32Array.from(...a);"),
    ("uint8array.of", "return Uint8Array.of(...a);"),
    ("uint32array.of", "return Uint32Array.of(...a);"),
    ("global.ArrayBuffer.new", "return new ArrayBuffer(...a);"),
    ("global.DataView.new", "return new DataView(...a);"),
    ("arraybuffer.isView", "return ArrayBuffer.isView(...a);"),
    (
        "crypto.getRandomValues",
        "return crypto.getRandomValues(...a);",
    ),
    ("global.parseFloat", "return parseFloat(...a);"),
    ("global.isNaN", "return isNaN(...a);"),
    ("global.isFinite", "return isFinite(...a);"),
    ("global.Function.new", "return new Function(...a);"),
    ("global.Function.call", "return Function(...a);"),
    ("global.eval.call", "return eval(...a);"),
    ("global.Error.call", "return Error(...a);"),
    ("global.TypeError.call", "return TypeError(...a);"),
    ("global.RangeError.call", "return RangeError(...a);"),
    ("global.SyntaxError.call", "return SyntaxError(...a);"),
    ("global.SyntaxError.new", "return new SyntaxError(...a);"),
    ("global.EvalError.call", "return EvalError(...a);"),
    ("global.EvalError.new", "return new EvalError(...a);"),
    ("global.ReferenceError.call", "return ReferenceError(...a);"),
    (
        "global.ReferenceError.new",
        "return new ReferenceError(...a);",
    ),
    ("global.URIError.call", "return URIError(...a);"),
    ("global.URIError.new", "return new URIError(...a);"),
    ("global.atob", "return atob(...a);"),
    ("global.btoa", "return btoa(...a);"),
    ("math.ceil", "return Math.ceil(...a);"),
    ("math.pow", "return Math.pow(...a);"),
    ("math.clz32", "return Math.clz32(...a);"),
    ("math.sign", "return Math.sign(...a);"),
    ("math.random", "return Math.random(...a);"),
    (
        "method.substring",
        "const s: string = 'abc'; return s.substring(...a);",
    ),
    (
        "method.substr",
        "const s: string = 'abc'; return s.substr(...a);",
    ),
    (
        "method.charAt",
        "const s: string = 'abc'; return s.charAt(...a);",
    ),
    (
        "method.trimStart",
        "const s: string = 'abc'; return s.trimStart(...a);",
    ),
    (
        "method.trimEnd",
        "const s: string = 'abc'; return s.trimEnd(...a);",
    ),
];

#[test]
fn a_spread_into_a_vr_row_is_never_a_c14_refusal() {
    assert_eq!(SITES.len(), 40);
    for (row, body) in SITES {
        let src = format!(
            "export function main(): unknown {{\n  const a: any[] = [\"YQ==\"];\n  {body}\n}}\n"
        );
        let options = crabpot::Options {
            runtime_module: Some("._crabpot_runtime".to_string()),
            ..crabpot::Options::default()
        };
        match crabpot::compile_modules(&[("src/a.ts", &src)], &options) {
            Ok(_) => panic!("{row}: a spread argument compiled"),
            Err(lines) => {
                let text = lines.join("\n");
                assert!(!text.contains("spread argument"), "{row}: {text}");
                assert!(text.contains("unsupported "), "{row}: {text}");
            }
        }
    }
}
