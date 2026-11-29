//! `metaspec docs build`: the generated pages of one docs site over one or more packs, or their
//! comparison with an output directory (`--check`).

use metaspec_core::manifest::Shape;
use metaspec_core::pack::Pack;
use metaspec_core::search::result;
use metaspec_core::tool;
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::time::{Duration, Instant};

fn kinds(kinds: &BTreeMap<&'static str, usize>) -> String {
    kinds
        .iter()
        .map(|(kind, n)| format!("{n} {kind}"))
        .collect::<Vec<_>>()
        .join(", ")
}

/// The search results given with `--result`, each as read: a `metaspec-result/1` valid against
/// its schemas ([`result::read`]) for a `parts-links/1` document of a pack of the site, each of
/// its scores (the baseline's and every variant's) of that pack and document, whose digest is
/// the one of the document as read, and at most one per document. The first file
/// that is not is refused, named in the reason.
fn results(packs: &[Pack], files: &[PathBuf]) -> Result<Vec<Value>, String> {
    let mut out: Vec<Value> = Vec::new();
    let mut seen: BTreeSet<(String, String)> = BTreeSet::new();
    for file in files {
        let shown = file.display();
        let text = std::fs::read_to_string(file)
            .map_err(|e| format!("the result {shown} cannot be read: {e}"))?;
        let found = result::read(&text).map_err(|issues| {
            let why: Vec<String> = issues.into_iter().map(|i| i.message).collect();
            format!(
                "the result {shown} is no valid {}: {}",
                result::FORMAT,
                why.join("; ")
            )
        })?;
        let scores = std::iter::once(("the baseline", &found.baseline.score))
            .chain(found.variants.iter().map(|v| (v.id.as_str(), &v.score)));
        for (of, score) in scores {
            if score.pack != found.pack || score.document != found.document {
                return Err(format!(
                    "the result {shown} is of {} {}, but the score of {of} is of {} {}",
                    found.pack, found.document, score.pack, score.document
                ));
            }
        }
        let Some(pack) = packs.iter().find(|p| p.manifest.pack == found.pack) else {
            return Err(format!(
                "the result {shown} is of the pack {}, which is no pack of the site",
                found.pack
            ));
        };
        let drawn = pack
            .manifest
            .documents
            .iter()
            .zip(&pack.documents)
            .filter(|(class, _)| class.shape == Shape::PartsLinks)
            .any(|(_, documents)| {
                documents
                    .iter()
                    .any(|d| d.path == found.document && d.value.is_some())
            });
        if !drawn {
            return Err(format!(
                "the result {shown} is of {}, which is no parts-links/1 document of the pack {}",
                found.document, found.pack
            ));
        }
        let bytes = std::fs::read(pack.root.join(&found.document))
            .map_err(|e| format!("the result {shown}: {} cannot be read: {e}", found.document))?;
        let digest = result::digest(&bytes);
        if digest != found.digest {
            return Err(format!(
                "the result {shown} is of {} with the digest {}; the document as read has {digest}",
                found.document, found.digest
            ));
        }
        if !seen.insert((found.pack.clone(), found.document.clone())) {
            return Err(format!(
                "the result {shown} is a second result of {} {}; a page draws one",
                found.pack, found.document
            ));
        }
        out.push(serde_json::from_str(&text).expect("a result read is JSON"));
    }
    Ok(out)
}

/// Builds the site of the loaded packs, with the search results of `files` on the pages of
/// their documents, and writes it to `out`, or with `check` compares it with `out` byte for
/// byte. Exit 0: written, or equal. Exit 1: a result is refused, a file cannot be written, or a
/// file differs. Exit 2: two packs of one name.
pub fn build(
    packs: &[Pack],
    files: &[PathBuf],
    out: &Path,
    check: bool,
    deadline: Duration,
    started: Instant,
) -> ExitCode {
    let given = match results(packs, files) {
        Ok(given) => given,
        Err(why) => {
            eprintln!("metaspec: {why}");
            return ExitCode::from(1);
        }
    };
    let state = tool::state_dir();
    let refs: Vec<&Pack> = packs.iter().collect();
    let built = match metaspec_docs::build(&refs, &given, state.as_deref(), deadline) {
        Ok(built) => built,
        Err(why) => {
            eprintln!("metaspec: {why}");
            return ExitCode::from(2);
        }
    };
    for (name, pack_kinds) in &built.packs {
        println!(
            "docs: {name}: {} pages ({})",
            pack_kinds.values().sum::<usize>(),
            kinds(pack_kinds)
        );
    }
    let secs = started.elapsed().as_secs_f64();
    let summary = format!(
        "{} pages of {} pack(s) and the page /",
        built.pages(),
        built.packs.len()
    );
    if check {
        let diff = metaspec_docs::check(out, &built);
        if diff.is_empty() {
            println!(
                "docs: {summary}, {} files, equal to {} ({secs:.1} s)",
                built.files.len(),
                out.display()
            );
            ExitCode::SUCCESS
        } else {
            for line in &diff {
                println!("docs: {line}");
            }
            println!(
                "docs: {} of {} files differ from a fresh generation; run metaspec docs build without --check",
                diff.len(),
                built.files.len()
            );
            ExitCode::from(1)
        }
    } else {
        match metaspec_docs::write(out, &built) {
            Ok(changed) => {
                let removed: Vec<&String> = changed
                    .iter()
                    .filter(|l| l.starts_with("removed:"))
                    .collect();
                for line in &removed {
                    println!("docs: {line}");
                }
                println!(
                    "docs: {summary}, {} files in {}: {} written, {} removed ({secs:.1} s)",
                    built.files.len(),
                    out.display(),
                    changed.len() - removed.len(),
                    removed.len()
                );
                ExitCode::SUCCESS
            }
            Err(why) => {
                eprintln!("metaspec: {why}");
                ExitCode::from(1)
            }
        }
    }
}
