//! J105-OC7: an object that holds a function under a name some class of the module has as a method.
//! `tests/fixtures/oc7/<name>.out` is what Node v26.13.0 prints for `<name>.ts`; the compiled module prints the same,
//! with the single-file and the split runtime.
use std::path::Path;
use std::process::Command;

fn as_node(name: &str) {
    let fixtures = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/oc7");
    let node = std::fs::read_to_string(fixtures.join(format!("{name}.out"))).unwrap();
    let python = std::env::var("CRABPOT_PYTHON").unwrap_or_else(|_| "python3".to_string());
    for split in [false, true] {
        let dir =
            std::env::temp_dir().join(format!("crabpot-oc7-{name}-{split}-{}", std::process::id()));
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

#[test]
fn a_fake_object_goes_where_a_real_one_goes() {
    as_node("duck");
}

/// J105-OC8.
#[test]
fn a_member_an_argument_writes_is_read_before_the_arguments() {
    as_node("read_first");
}

/// J105-OC8: an async static method hands on its `this` by `super.m()`, whatever subclass it is called on.
#[test]
fn an_async_static_method_hands_on_its_this() {
    as_node("static_super_async");
}

/// J105-PF3.
#[test]
fn a_method_of_the_function_a_class_extends_is_called_unless_hidden() {
    as_node("function_base");
}

/// What stays loud: no function there, a member JS reads before the arguments run, a method that reads a foreign `this`.
#[test]
fn a_call_that_would_answer_wrongly_stops() {
    let outside = [".send() on", "is outside the subset"];
    let foreign = ["is not an instance of its class", "is outside the subset"];
    for (name, object, says) in [
        ("missing", "{}", outside),
        ("number", "{ send: 5 }", outside),
        ("getter", "{ get send() { return (x) => x; } }", outside),
        (
            "inherited",
            "Object.create({ get send() { return (x) => x; } })",
            outside,
        ),
        ("class", "new Got()", outside),
        ("static", "Fixed", outside),
        (
            "function",
            "Object.defineProperty(() => 1, 'send', { get() { return (x) => x; } })",
            outside,
        ),
        ("trap", "new Proxy({}, { get: () => (x) => x })", outside),
        (
            "under",
            "new Proxy({ get send() { return (x) => x; } }, {})",
            outside,
        ),
        ("reads", "{ send: new Bus().read }", foreign),
        ("closure", "{ send: new Bus().inner }", foreign),
        ("returns", "{ send: new Bus().self }", foreign),
        ("super", "{ send: new Sub().send }", foreign),
    ] {
        let dir =
            std::env::temp_dir().join(format!("crabpot-oc7-loud-{name}-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let source = format!(
            "class Bus {{ n = 1; send(x) {{ return x; }} read() {{ return this.n; }} inner() {{ return [1].map(() => this.n); }} self() {{ return this; }} }}\nclass Sub extends Bus {{ send(x) {{ return super.send(x); }} }}\nclass Fixed {{ static get send() {{ return (x) => x; }} }}\nclass Got {{ get send() {{ return (x) => x; }} }}\nconst use = (o) => o.send(1);\nuse({object});\nconsole.log('answered');\n"
        );
        std::fs::write(dir.join("main.mjs"), source).unwrap();
        let out = Command::new(env!("CARGO_BIN_EXE_crabpot"))
            .args(["main.mjs", "-o", "main.py"])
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
            !out.status.success() && says.iter().all(|s| stderr.contains(s)),
            "{name}: {stderr}{}",
            String::from_utf8_lossy(&out.stdout)
        );
        std::fs::remove_dir_all(dir).unwrap();
    }
}
