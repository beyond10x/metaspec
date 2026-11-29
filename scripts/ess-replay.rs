//! A stand-in for `ess` in the smoke step of `.github/workflows/release.yml`, built there with
//! `rustc`: no ess release runs on Windows, so every target's smoke step uses it alike. It answers
//! `ess specify compile --path . --format json`, the one call `metaspec pack check` makes, with
//! the bytes of the file `ESS_REPLAY_ANSWER` names: the answer the real ess gave on the same
//! blocks earlier in the same workflow run. `ess --version` prints `ess replay`. Any other call,
//! or no readable answer, exits 2 with a line on stderr.

use std::io::Write;
use std::process::ExitCode;

const COMPILE: [&str; 6] = ["specify", "compile", "--path", ".", "--format", "json"];

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args == ["--version"] {
        println!("ess replay");
        return ExitCode::SUCCESS;
    }
    if args != COMPILE {
        eprintln!("ess replay: answers only `ess {}`", COMPILE.join(" "));
        return ExitCode::from(2);
    }
    let Some(answer) = std::env::var_os("ESS_REPLAY_ANSWER") else {
        eprintln!("ess replay: ESS_REPLAY_ANSWER names no answer");
        return ExitCode::from(2);
    };
    match std::fs::read(&answer) {
        Ok(bytes) => match std::io::stdout().write_all(&bytes) {
            Ok(()) => ExitCode::SUCCESS,
            Err(error) => {
                eprintln!("ess replay: the answer cannot be written: {error}");
                ExitCode::from(2)
            }
        },
        Err(error) => {
            eprintln!(
                "ess replay: {} cannot be read: {error}",
                answer.to_string_lossy()
            );
            ExitCode::from(2)
        }
    }
}
