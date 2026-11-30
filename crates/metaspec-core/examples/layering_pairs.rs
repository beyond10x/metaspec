//! The dependency pairs the measure layering reads from a compiled model, for the acceptance row
//! `quality:layering-pairs` (`scripts/acceptance.d/spec-quality-layering.sh`, D426).
//!
//! `cargo run -p metaspec-core --example layering_pairs -- <compile.json>` prints `<from> <to>`
//! for each pair of domains of [`layering::dependencies`], one per line, sorted. Exit 2 when the
//! file cannot be read, or the model is one [`layering::unreadable`] names.

use metaspec_core::quality::spec::layering;
use std::process::ExitCode;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [path] = args.as_slice() else {
        eprintln!("usage: layering_pairs <compile.json>");
        return ExitCode::from(2);
    };
    let model: serde_json::Value = match std::fs::read_to_string(path)
        .map_err(|e| e.to_string())
        .and_then(|t| serde_json::from_str(&t).map_err(|e| e.to_string()))
    {
        Ok(model) => model,
        Err(why) => {
            eprintln!("layering_pairs: {path}: {why}");
            return ExitCode::from(2);
        }
    };
    if let Some(why) = layering::unreadable(&model) {
        eprintln!("layering_pairs: {path}: {why}");
        return ExitCode::from(2);
    }
    for d in layering::dependencies(&model) {
        println!("{} {}", d.from, d.to);
    }
    ExitCode::SUCCESS
}
