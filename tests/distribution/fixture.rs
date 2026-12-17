fn main() {
    if std::env::args().nth(1).as_deref() == Some("--version") {
        println!("fixture-only 0.0.0");
    } else {
        eprintln!("Distribution test fixture, not a compiler");
        std::process::exit(2);
    }
}
