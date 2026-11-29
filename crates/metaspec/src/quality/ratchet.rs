//! `metaspec quality ratchet`: every value of the given reports held against its baseline per
//! pack and measure (`metaspec_core::quality::ratchet`). Without `--baselines` the baselines of
//! a public report, and of a fixture pack measured with the manifest the checkout carries, are
//! in the checkout of metaspec that holds the current directory, `quality/baselines/`, and those
//! of every other report in the user's state directory.

use metaspec_core::quality::catalogue;
use metaspec_core::quality::ratchet::{self, Place};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

pub fn run(reports: &[PathBuf], baselines: Option<&Path>) -> ExitCode {
    let catalogue = match catalogue::embedded() {
        Ok(catalogue) => catalogue,
        Err(issues) => {
            for e in issues {
                eprintln!("metaspec: {} {}: {}", e.code, e.subject, e.message);
            }
            return ExitCode::from(1);
        }
    };
    let place = match baselines {
        Some(dir) => Place::Dir(dir.to_path_buf()),
        None => Place::by_pack(
            std::env::current_dir()
                .ok()
                .and_then(|dir| ratchet::checkout(&dir)),
        ),
    };
    let held = ratchet::ratchet(reports, &place, &catalogue);
    print!("{}", held.out);
    eprint!("{}", held.err);
    ExitCode::from(held.code)
}
