//! J105-OC5: ordinary programs that compiled and stopped at run time. `tests/fixtures/oc5/<name>.out` is what Node
//! v26.13.0 prints for `<name>.ts`; the compiled module prints the same, with the single-file and the split runtime.
use std::path::Path;
use std::process::Command;

fn as_node(name: &str) {
    let fixtures = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/oc5");
    let node = std::fs::read_to_string(fixtures.join(format!("{name}.out"))).unwrap();
    let python = std::env::var("CRABPOT_PYTHON").unwrap_or_else(|_| "python3".to_string());
    for split in [false, true] {
        let dir =
            std::env::temp_dir().join(format!("crabpot-oc5-{name}-{split}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let crabpot = |args: &[&str]| {
            let out = Command::new(env!("CARGO_BIN_EXE_crabpot"))
                .args(args)
                .current_dir(&dir)
                .output()
                .unwrap();
            let stderr = String::from_utf8_lossy(&out.stderr);
            assert!(out.status.success(), "{name}: {stderr}");
        };
        std::fs::copy(fixtures.join(format!("{name}.ts")), dir.join("main.ts")).unwrap();
        let args: &[&str] = if split {
            crabpot(&["main.ts", "--out-dir", "pkg"]);
            &["-m", "pkg.main"]
        } else {
            crabpot(&["main.ts", "-o", "main.py"]);
            &["main.py"]
        };
        let out = Command::new(&python)
            .args(args)
            .current_dir(&dir)
            .output()
            .unwrap();
        let stderr = String::from_utf8_lossy(&out.stderr);
        let stdout = String::from_utf8_lossy(&out.stdout);
        assert!(out.status.success(), "{name}, split {split}: {stderr}");
        assert_eq!(stdout, node, "{name}, split {split}");
        std::fs::remove_dir_all(dir).unwrap();
    }
}

/// Item 1: `new Error(m, { cause })`.
#[test]
fn an_error_has_its_cause() {
    as_node("cause");
}

/// Item 2: `const { send } = m`, `m.send` of a receiver the compiler does not know: the method, its `this` undefined.
#[test]
fn a_method_is_a_value() {
    as_node("method_value");
}

/// What `_js_cls_reads_this` keeps loud: a bare call of a method that names `this.constructor`, `super` or a private
/// name (Node answers or throws; run with `self` undefined, the Python would say something else), and a foreign `this`.
#[test]
fn a_bare_call_that_would_answer_wrongly_stops() {
    for (name, member, call) in [
        ("constructor", "f() { return this.constructor; }", "f()"),
        (
            "nested",
            "f() { return [1].map(() => this.constructor); }",
            "f()",
        ),
        (
            "exported",
            "f() { return [1].map((x) => { const g = () => this.constructor; return g(); }); }",
            "f()",
        ),
        ("super", "f() { return super.hi(); }", "f()"),
        ("private", "#p = 1; f() { return this.#p; }", "f()"),
        ("brand", "#p = 1; f() { return #p in this; }", "f()"),
        (
            "async",
            "async f() { await null; return this.constructor; }",
            "f()",
        ),
        (
            "foreign",
            "n = 1; f() { return this.n; }",
            "f.call({ n: 2 })",
        ),
    ] {
        let dir =
            std::env::temp_dir().join(format!("crabpot-oc5-loud-{name}-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let source = format!(
            "class B {{ hi() {{ return 'hi'; }} }}\nexport class M extends B {{ {member} }}\nconst m: any = new M();\nconst f = m.f;\ntry {{ {call}; }} catch {{}}\nconsole.log('answered');\n"
        );
        std::fs::write(dir.join("main.ts"), source).unwrap();
        let out = Command::new(env!("CARGO_BIN_EXE_crabpot"))
            .args(["main.ts", "-o", "main.py"])
            .current_dir(&dir)
            .output()
            .unwrap();
        let stderr = String::from_utf8_lossy(&out.stderr);
        assert!(out.status.success(), "{name}: {stderr}");
        let python = std::env::var("CRABPOT_PYTHON").unwrap_or_else(|_| "python3".to_string());
        let out = Command::new(python)
            .arg("main.py")
            .current_dir(&dir)
            .output()
            .unwrap();
        let stderr = String::from_utf8_lossy(&out.stderr);
        assert!(
            !out.status.success() && stderr.contains("is not an instance of its class is outside"),
            "{name}: {stderr}{}",
            String::from_utf8_lossy(&out.stdout)
        );
        std::fs::remove_dir_all(dir).unwrap();
    }
}

/// Item 3: the program's own `constructor` key is data (a guard: right at 75be9e5f too).
#[test]
fn a_constructor_key_is_the_programs_own() {
    as_node("constructor_key");
}
