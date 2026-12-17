//! The `crabpot` command; everything it does is `crabpot::cli::run` (`src/cli.rs`).

fn main() -> std::process::ExitCode {
    crabpot::cli::run(std::env::args().skip(1).collect())
}
