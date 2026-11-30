//! `metaspec diff`: two variants of a document of one pack (D490 to D499). Each document is
//! checked by the pack's tool and laid out as `metaspec render` lays it out; what differs
//! (`metaspec_core::diff`) is then marked on the scenes of both (`metaspec_layout::diff`), and
//! the whole is written as `metaspec-diff/1`.

use crate::render::state_word;
use crate::{NotRead, PackArgs, usage};
use clap::Args;
use metaspec_core::diff::{self, Entry, Summary, Variant};
use metaspec_core::graph::{self, Graph};
use metaspec_core::manifest::{DocumentClass, Shape};
use metaspec_core::pack::Pack;
use metaspec_core::paths::{relative_inside, resolved_inside, shown};
use metaspec_core::search::result::digest;
use metaspec_core::tool::{self, CheckState};
use metaspec_layout::diff::{Side, mark};
use metaspec_layout::nests::{Nests, layout_nesting};
use metaspec_layout::scene::Scene;
use metaspec_layout::{Style, layout, views_of_checked};
use serde::Serialize;
use std::path::PathBuf;
use std::process::ExitCode;
use std::time::Duration;

/// The arguments of `metaspec diff`: `[NAME | --manifest FILE] --pack DIR BASE OTHER`.
#[derive(Args)]
pub struct DiffArgs {
    /// The name of a pack metaspec knows, then the two documents; after --manifest, the two
    /// documents alone. Each is a path inside the pack, relative to it.
    #[arg(value_name = "NAME | BASE OTHER", num_args = 2..=3, required = true)]
    words: Vec<String>,
    /// The manifest of a pack metaspec does not know, such as a private pack. It lies outside
    /// the pack.
    #[arg(long, value_name = "FILE")]
    manifest: Option<PathBuf>,
    /// The pack directory. Every path of the manifest, and both documents, are relative to it.
    #[arg(long = "pack", value_name = "DIR")]
    dir: PathBuf,
    /// The manifest of the pack this pack's manifest `extends`, when metaspec does not know it.
    #[arg(long, value_name = "FILE")]
    extends: Option<PathBuf>,
    /// The directory of the pack this pack's manifest `extends`.
    #[arg(long = "base-pack", value_name = "DIR")]
    base_pack: Option<PathBuf>,
    /// The file the diff is written to; stdout without it.
    #[arg(long, value_name = "FILE")]
    out: Option<PathBuf>,
    /// Seconds one run of the tool may take before it is killed.
    #[arg(long, value_name = "SECONDS", default_value_t = 30.0)]
    deadline: f64,
}

/// One document as the diff names it.
#[derive(Serialize)]
struct Named {
    document: String,
    digest: String,
}

/// The scenes of both documents.
#[derive(Serialize)]
struct Scenes {
    base: Vec<Scene>,
    other: Vec<Scene>,
}

/// `metaspec-diff/1`.
#[derive(Serialize)]
struct Diff {
    format: &'static str,
    pack: String,
    base: Named,
    other: Named,
    summary: Summary,
    changes: Vec<Entry>,
    scenes: Scenes,
}

/// A document of the pack read for the diff: its class, path, digest and graph.
struct Read<'a> {
    class: &'a DocumentClass,
    path: String,
    digest: String,
    graph: Graph,
}

/// Runs `metaspec diff`. Exit 0 when the diff is written; 1 when the pack is refused, the check
/// of a document did not answer (its state is printed) or `--out` cannot be written (D547); 2 on
/// bad usage, a document outside the pack or one that is no `parts-links/1` document of it.
pub fn run(args: DiffArgs) -> ExitCode {
    let deadline = match crate::deadline(args.deadline) {
        Ok(deadline) => deadline,
        Err(code) => return code,
    };
    let mut words = args.words;
    let (name, other, base) = match (words.len(), &args.manifest) {
        (2, Some(_)) => (None, words.pop(), words.pop()),
        (3, None) => {
            let other = words.pop();
            let base = words.pop();
            (words.pop(), other, base)
        }
        (_, Some(_)) => {
            return usage(NotRead::Usage(String::from(
                "after --manifest, metaspec diff takes the two documents alone",
            )));
        }
        _ => {
            return usage(NotRead::Usage(String::from(
                "metaspec diff takes a pack name and two documents, or --manifest and two documents",
            )));
        }
    };
    let (Some(base), Some(other)) = (base, other) else {
        return usage(NotRead::Usage(String::from(
            "metaspec diff takes two documents",
        )));
    };
    let pack = PackArgs {
        name,
        manifest: args.manifest,
        dir: args.dir,
        extends: args.extends,
        base_pack: args.base_pack,
    };
    let (report, loaded) = match pack.load() {
        Ok(loaded) => loaded,
        Err(why) => return usage(why),
    };
    let Some(pack) = loaded else {
        eprint!("{}", report.text());
        return ExitCode::from(1);
    };
    let (a, b) = match (read(&pack, &base), read(&pack, &other)) {
        (Ok(a), Ok(b)) => (a, b),
        (Err(why), _) | (_, Err(why)) => {
            eprintln!("metaspec: {why}");
            return ExitCode::from(2);
        }
    };
    let nests = Nests::of_pack(&pack);
    let style = Style::of_pack(&pack);
    let state = tool::state_dir();
    let mut drawn = Vec::new();
    for doc in [&a, &b] {
        match scenes(&pack, doc, &nests, &style, state.as_deref(), deadline) {
            Ok(scenes) => drawn.push(scenes),
            Err(why) => {
                eprintln!("metaspec: {why}");
                return ExitCode::from(1);
            }
        }
    }
    let changes = metaspec_layout::diff::compare(
        Variant {
            graph: &a.graph,
            digest: Some(&a.digest),
        },
        Variant {
            graph: &b.graph,
            digest: Some(&b.digest),
        },
        &nests,
    );
    let other_scenes = drawn.pop().unwrap_or_default();
    let mut base_scenes = drawn.pop().unwrap_or_default();
    let mut other_scenes = other_scenes;
    for s in &mut base_scenes {
        mark(s, &a.graph, &changes, Side::Base, &nests);
    }
    for s in &mut other_scenes {
        mark(s, &b.graph, &changes, Side::Other, &nests);
    }
    let out = Diff {
        format: diff::FORMAT,
        pack: pack.manifest.pack.clone(),
        base: Named {
            document: a.path,
            digest: a.digest,
        },
        other: Named {
            document: b.path,
            digest: b.digest,
        },
        summary: Summary::of(&changes),
        changes,
        scenes: Scenes {
            base: base_scenes,
            other: other_scenes,
        },
    };
    let text = match serde_json::to_string_pretty(&out) {
        Ok(text) => text + "\n",
        Err(error) => {
            eprintln!("metaspec: the diff does not serialize: {error}");
            return ExitCode::from(1);
        }
    };
    match &args.out {
        None => print!("{text}"),
        Some(path) => {
            if let Err(e) = std::fs::write(path, &text) {
                eprintln!("metaspec: {} cannot be written: {e}", path.display());
                return ExitCode::from(1);
            }
            let s = &out.summary;
            println!(
                "diff: {} {} -> {}: {} added, {} removed, {} changed, {} inside; {}",
                out.pack,
                out.base.document,
                out.other.document,
                s.added,
                s.removed,
                s.changed,
                s.inside,
                path.display()
            );
        }
    }
    ExitCode::SUCCESS
}

/// The document `document` names: a readable document of a `parts-links/1` class of the pack,
/// or why it is refused.
fn read<'a>(pack: &'a Pack, document: &str) -> Result<Read<'a>, String> {
    relative_inside(document).map_err(|why| format!("the document is refused: {why}"))?;
    let resolved = resolved_inside(&pack.root, &pack.root.join(document))
        .map_err(|_| format!("the document is refused: {document} is no file inside the pack"))?;
    if !resolved.is_file() {
        return Err(format!(
            "the document is refused: {document} is no file inside the pack"
        ));
    }
    let path = shown(&pack.root, &resolved);
    let blocks = pack.manifest.blocks();
    pack.manifest
        .documents
        .iter()
        .zip(&pack.documents)
        .filter(|(class, _)| class.shape == Shape::PartsLinks)
        .find_map(|(class, documents)| {
            let d = documents.iter().find(|d| d.path == path)?;
            let value = d.value.as_ref()?;
            let digest = match &d.digest {
                Some(digest) => digest.clone(),
                None => digest(&std::fs::read(&resolved).ok()?),
            };
            Some(Read {
                class,
                graph: graph::read_with_aliases(
                    class,
                    &path,
                    value,
                    &blocks.fields(),
                    &blocks.aliases,
                ),
                path: path.clone(),
                digest,
            })
        })
        .ok_or_else(|| {
            format!("the document is refused: {path} is no parts-links/1 document of the pack")
        })
}

/// The scenes of one document as its page lays them out: the check of the pack's tool, then
/// each view of its class. Why not, when the check did not answer.
fn scenes(
    pack: &Pack,
    doc: &Read<'_>,
    nests: &Nests,
    style: &Style,
    state: Option<&std::path::Path>,
    deadline: Duration,
) -> Result<Vec<Scene>, String> {
    let mut check = tool::check(pack, &doc.path, Some(&doc.graph), state, deadline);
    if check.state != CheckState::Ran {
        return Err(format!(
            "diff: {} {}: check {}: {}",
            pack.manifest.pack,
            doc.path,
            state_word(check.state),
            check.message.as_deref().unwrap_or("")
        ));
    }
    // A digest no document has is metaspec's own finding, after the tool's (D464).
    if let Some(result) = check.result.as_mut() {
        result.findings.extend(nests.findings(&doc.graph));
    }
    let findings = check.findings().to_vec();
    Ok(views_of_checked(doc.class, &doc.graph, &findings)
        .iter()
        .map(|view| {
            if nests.documents.is_empty() {
                layout(&doc.graph, view, style, &findings)
            } else {
                layout_nesting(&doc.graph, view, style, &findings, nests, Some(&doc.digest))
            }
        })
        .collect())
}
