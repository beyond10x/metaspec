//! metaspec: one docs site and one studio for every specification pack.

mod diff;
mod docs;
mod page;
mod quality;
mod quality_page;
mod render;
mod score;
mod search;

use clap::{Args, Parser, Subcommand};
use metaspec_core::{Issue, Manifest, Report, ess_compile, known, pack, tool, words};
use std::path::PathBuf;
use std::process::ExitCode;
use std::time::{Duration, Instant};

#[derive(Parser)]
#[command(
    name = "metaspec",
    version,
    about = "One docs site and one studio for every specification pack."
)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Work with a pack.
    Pack {
        #[command(subcommand)]
        command: PackCommand,
    },
    /// Trust the tool a pack's manifest names, so that metaspec may run it.
    ///
    /// Records the digest of the manifest's `tool` section (the base pack's, when the manifest
    /// `extends` a pack and inherits its tool; give --base-pack) for the pack directory in
    /// `$XDG_STATE_HOME/metaspec/trust.json` (default `~/.local/state/metaspec`). A changed `tool`
    /// section is not trusted until it is trusted again. Exits 0 when recorded, 1 when the
    /// manifest names no tool or cannot be read, 2 on bad usage.
    Trust {
        #[command(flatten)]
        pack: PackArgs,
    },
    /// Write one self-contained HTML page per document that is drawn (`parts-links/1`), with
    /// each view of its class and the findings of the pack's tool, and an index page.
    ///
    /// The tool's check runs only for a trusted pack (`metaspec trust`); a run over the
    /// deadline is killed and the page says so. Exits 0 when the pages are written, 1 when the
    /// pack is refused or a page cannot be written, 2 on bad usage.
    Render {
        #[command(flatten)]
        pack: PackArgs,
        /// The directory the pages are written to.
        #[arg(long, value_name = "DIR")]
        out: PathBuf,
        /// Seconds one run of the tool may take before it is killed.
        #[arg(long, value_name = "SECONDS", default_value_t = 30.0)]
        deadline: f64,
        /// A report `metaspec quality kpis --json` or `metaspec quality spec --json` wrote
        /// (metaspec-quality/1); its page, quality.html, is written beside index.html.
        /// Repeatable.
        #[arg(long = "quality", value_name = "REPORT")]
        quality: Vec<PathBuf>,
    },
    /// Score one document: the check of the pack's tool, its validity, its gated findings and
    /// each KPI value it answered with the direction and the gate of its catalogue row.
    ///
    /// `[NAME | --manifest FILE] --pack DIR DOCUMENT`; DOCUMENT is a path inside the pack,
    /// relative to DIR. The tool's check runs only for a trusted pack (`metaspec trust`); a run
    /// over the deadline is killed. A direction is the row's `direction` word in the manifest's
    /// `kpis.directions` (default higher_is_better and lower_is_better), else none. With --json
    /// one JSON document, format metaspec-score/1. Exits 0 when the document is scored, 1 when
    /// the pack is refused or the check did not answer (not trusted, refused, timed out,
    /// failed; its state is printed), 2 on bad usage or a document outside the pack.
    Score {
        #[command(flatten)]
        args: ScoreArgs,
        /// Print one JSON document, format metaspec-score/1.
        #[arg(long)]
        json: bool,
        /// Seconds one run of the tool may take before it is killed.
        #[arg(long, value_name = "SECONDS", default_value_t = 30.0)]
        deadline: f64,
        #[command(flatten)]
        flags: score::Flags,
    },
    /// Search the marked values of one document: score the original (the baseline), then the
    /// candidates of its space, each by one run of the pack's check, and write every scored
    /// candidate as metaspec-result/1.
    ///
    /// `[NAME | --manifest FILE] --pack DIR DOCUMENT`; DOCUMENT is a parts-links/1 document
    /// inside the pack, relative to DIR, with at least one marked place. Strategy enumerate: the
    /// points of the space from 1 up; when there are more than --budget, --budget of them drawn
    /// without repeat by the stream of --seed (SplitMix64; the result then records the seed, else
    /// null). A space of more points than a 64-bit number holds is refused. A run over its deadline
    /// (the smaller of --deadline and the time left of --time-limit) is killed and its candidate
    /// listed as timed_out; a refused or failed check is listed in its state. No best is picked.
    /// The original document is not changed. The result goes to --out or stdout. Exits 0 when a
    /// result is written, 1 when the pack is refused, its tool not trusted (`metaspec trust`),
    /// its manifest without a check adapter, the document no parts-links/1 document of the pack
    /// or without a marked place, 2 on bad usage.
    Search(search::SearchArgs),
    /// Compare two variants of a document: what differs, part by part and link by link and
    /// inside the documents their parts nest, and the scenes of both with it marked.
    ///
    /// `[NAME | --manifest FILE] --pack DIR BASE OTHER`; BASE and OTHER are parts-links/1
    /// documents inside the pack, relative to DIR. Each is checked by the pack's tool (trusted
    /// with `metaspec trust`) and laid out as `metaspec render` lays it out; nothing moves. The
    /// diff, format metaspec-diff/1, goes to --out or stdout: the two documents and their
    /// digests, a summary, the changes and the scenes of both, the base's marked with what was
    /// removed, changed or is inside, the other's with what was added, changed or is inside.
    /// Exits 0 when the diff is written, 1 when the pack is refused, a check did not answer
    /// (its state is printed) or --out cannot be written, 2 on bad usage or a document outside the pack or of no
    /// parts-links/1 class.
    Diff(diff::DiffArgs),
    /// The docs site of a pack.
    Docs {
        #[command(subcommand)]
        command: DocsCommand,
    },
    /// Measure the quality of a pack: its KPI catalogue, its specification, and the ratchet
    /// that holds each value against a baseline.
    Quality {
        #[command(subcommand)]
        command: quality::QualityCommand,
    },
}

#[derive(Subcommand)]
enum DocsCommand {
    /// Write the generated pages of one docs site over one or more packs.
    ///
    /// One pack: `[NAME | --manifest FILE] --pack DIR`. Several: `--pack NAME=DIR` or
    /// `--pack FILE=DIR` once per pack, where FILE is a manifest (a path with a `/`, or ending
    /// in `.yaml` or `.yml`) and NAME a pack metaspec knows.
    ///
    /// Per pack under OUT/<pack>/ (routed below /<pack>): one MDX page and its data
    /// (metaspec-page/1) per page and site.json (metaspec-site/1: the sidebar, the pages, the
    /// presentation table). For the site: index.json (metaspec-index/1: per pack its counts and
    /// the check of its documents), _index/index.mdx (the page /, the packs in a table) and
    /// palette.css.
    ///
    /// Pages of a pack: the pack, the layer map, one per block, planned blocks, the KPI
    /// catalogue, per document class an index and one per document, the rules. The tool's
    /// `check` runs only for a trusted pack (`metaspec trust`). OUT is metaspec's: a file there
    /// that the build does not write is removed, and a directory that holds other files is
    /// refused. With --check nothing is written: exit 1 lists every file that differs, is
    /// missing or is not owned.
    ///
    /// A search result given with --result (metaspec-result/1) is drawn in the section Run of
    /// the page of its document. Exit 0 when written or equal, 1 when a pack or a result is
    /// refused or a file differs, 2 on bad usage.
    Build {
        /// The name of a pack metaspec knows, when the site holds one pack.
        #[arg(value_name = "NAME", conflicts_with = "manifest")]
        name: Option<String>,
        /// The manifest of the one pack of the site, when metaspec does not know it.
        #[arg(long, value_name = "FILE")]
        manifest: Option<PathBuf>,
        /// The pack directory, after NAME or --manifest; else NAME=DIR or FILE=DIR, once per
        /// pack of the site.
        #[arg(
            long = "pack",
            value_name = "DIR | NAME=DIR | FILE=DIR",
            required = true
        )]
        packs: Vec<String>,
        /// The manifest the one pack's manifest `extends`, when metaspec does not know it.
        #[arg(long, value_name = "FILE")]
        extends: Option<PathBuf>,
        /// The directory of the pack the one pack's manifest `extends`, which the sections it
        /// leaves out are read in.
        #[arg(long = "base-pack", value_name = "DIR")]
        base_pack: Option<PathBuf>,
        /// The output directory.
        #[arg(long, value_name = "DIR")]
        out: PathBuf,
        /// Compare with OUT byte for byte instead of writing.
        #[arg(long)]
        check: bool,
        /// A search result, metaspec-result/1, of a document of the site: its page draws it.
        /// Repeatable, one per document. A result for another pack or document, an invalid
        /// one, or one whose digest differs from the document as read refuses the build.
        #[arg(long = "result", value_name = "FILE")]
        results: Vec<PathBuf>,
        /// Seconds one run of the tool may take before it is killed.
        #[arg(long, value_name = "SECONDS", default_value_t = 30.0)]
        deadline: f64,
    },
}

#[derive(Subcommand)]
enum PackCommand {
    /// Load a pack and print its counts and what metaspec has to say about it.
    ///
    /// Compiles the blocks with `ess specify compile` and executes nothing of the pack. Exits 0
    /// when the pack loads (warnings included), 1 when it is refused, 2 on bad usage.
    Check {
        #[command(flatten)]
        pack: PackArgs,
        /// Print one JSON document, format metaspec-pack-check/1.
        #[arg(long)]
        json: bool,
    },
    /// Print the words of a pack, one `<kind> <word>` per line: its block, layer, link, KPI and
    /// rule names.
    ///
    /// Exits 0 when the pack loads, 1 when it is refused, 2 on bad usage.
    Words {
        #[command(flatten)]
        pack: PackArgs,
    },
    /// Print the names of the packs metaspec knows, one per line: the manifests under its
    /// `packs/`.
    Known,
}

/// Which pack: its manifest (metaspec's, by the name of a pack metaspec knows or by a path) and
/// its directory. A pack directory holds nothing of metaspec.
#[derive(Args)]
struct PackArgs {
    /// The name of a pack metaspec knows; its manifest is metaspec's `packs/<NAME>.yaml`.
    #[arg(
        value_name = "NAME",
        conflicts_with = "manifest",
        required_unless_present = "manifest"
    )]
    name: Option<String>,
    /// The manifest of a pack metaspec does not know, such as a private pack. It lies outside
    /// the pack.
    #[arg(long, value_name = "FILE")]
    manifest: Option<PathBuf>,
    /// The pack directory. Every path of the manifest is relative to it.
    #[arg(long = "pack", value_name = "DIR")]
    dir: PathBuf,
    /// The manifest of the pack this pack's manifest `extends`, when metaspec does not know it.
    #[arg(long, value_name = "FILE")]
    extends: Option<PathBuf>,
    /// The directory of the pack this pack's manifest `extends`. The `blocks`, `kpis` and `tool`
    /// the manifest leaves out are the base pack's, and their paths are read in this directory.
    #[arg(long = "base-pack", value_name = "DIR")]
    base_pack: Option<PathBuf>,
}

/// The pack and the document of `metaspec score`: `NAME DOCUMENT`, or `DOCUMENT` after
/// `--manifest`.
#[derive(Args)]
struct ScoreArgs {
    /// The name of a pack metaspec knows, then the document; after --manifest, the document
    /// alone. The document is a path inside the pack, relative to it.
    #[arg(value_name = "NAME | DOCUMENT", num_args = 1..=2, required = true)]
    words: Vec<String>,
    /// The manifest of a pack metaspec does not know, such as a private pack. It lies outside
    /// the pack.
    #[arg(long, value_name = "FILE")]
    manifest: Option<PathBuf>,
    /// The pack directory. Every path of the manifest, and the document, is relative to it.
    #[arg(long = "pack", value_name = "DIR")]
    dir: PathBuf,
    /// The manifest of the pack this pack's manifest `extends`, when metaspec does not know it.
    #[arg(long, value_name = "FILE")]
    extends: Option<PathBuf>,
    /// The directory of the pack this pack's manifest `extends`.
    #[arg(long = "base-pack", value_name = "DIR")]
    base_pack: Option<PathBuf>,
}

impl ScoreArgs {
    /// The pack and the document, or why the words do not name them.
    fn split(self, verb: &str) -> Result<(PackArgs, String), String> {
        let mut words = self.words;
        let document = words.pop().unwrap_or_default();
        let name = match (words.pop(), &self.manifest) {
            (None, None) => {
                return Err(format!(
                    "metaspec {verb} takes a pack name and a document, or --manifest and a document"
                ));
            }
            (Some(_), Some(_)) => {
                return Err(format!(
                    "after --manifest, metaspec {verb} takes the document alone"
                ));
            }
            (name, _) => name,
        };
        Ok((
            PackArgs {
                name,
                manifest: self.manifest,
                dir: self.dir,
                extends: self.extends,
                base_pack: self.base_pack,
            },
            document,
        ))
    }
}

/// Why a pack was not read.
enum NotRead {
    /// Bad usage: a name metaspec does not know.
    Usage(String),
    /// The manifest is refused.
    Refused(Vec<Issue>),
}

impl PackArgs {
    /// The manifest the arguments name.
    fn manifest(&self) -> Result<Manifest, NotRead> {
        let read = match (&self.name, &self.manifest) {
            (_, Some(path)) => pack::read_manifest(path),
            (Some(name), None) => match pack::known_manifest(name) {
                Some(read) => read,
                None => {
                    return Err(NotRead::Usage(format!(
                        "metaspec knows no pack {name}; it knows: {}. A pack it does not know is read with --manifest <file>",
                        known::names().join(", ")
                    )));
                }
            },
            (None, None) => return Err(NotRead::Usage(String::from("a pack name or --manifest"))),
        };
        read.map_err(NotRead::Refused)
    }

    /// Where the pack the manifest `extends` is: `--extends` and `--base-pack`.
    fn base(&self) -> pack::BaseArgs<'_> {
        pack::BaseArgs {
            manifest: self.extends.as_deref(),
            dir: self.base_pack.as_deref(),
        }
    }

    /// Loads the pack: the report, with what metaspec says about `extends`, and the pack when it
    /// loads.
    fn load(&self) -> Result<(Report, Option<pack::Pack>), NotRead> {
        let manifest = match self.manifest() {
            Ok(manifest) => manifest,
            Err(NotRead::Refused(errors)) => {
                return Ok((Report::refused(errors, Vec::new()), None));
            }
            Err(usage) => return Err(usage),
        };
        Ok(pack::load_extending(
            &self.dir,
            manifest,
            self.base(),
            &ess_compile,
        ))
    }
}

/// The packs of one docs site: the one pack of `[NAME | --manifest FILE] --pack DIR`, or one per
/// `--pack NAME=DIR` and `--pack FILE=DIR`.
fn site_packs(
    name: Option<String>,
    manifest: Option<PathBuf>,
    packs: Vec<String>,
    extends: Option<PathBuf>,
    base_pack: Option<PathBuf>,
) -> Result<Vec<PackArgs>, String> {
    if name.is_some() || manifest.is_some() {
        let [dir] = <[String; 1]>::try_from(packs).map_err(|_| {
            String::from(
                "after a pack name or --manifest, --pack takes the one pack's directory; for several packs give --pack NAME=DIR or --pack FILE=DIR for each",
            )
        })?;
        return Ok(vec![PackArgs {
            name,
            manifest,
            dir: PathBuf::from(dir),
            extends,
            base_pack,
        }]);
    }
    if extends.is_some() || base_pack.is_some() {
        return Err(String::from(
            "--extends and --base-pack are for one pack, named by NAME or --manifest",
        ));
    }
    packs
        .iter()
        .map(|spec| {
            let Some((which, dir)) = spec.split_once('=') else {
                return Err(format!(
                    "--pack {spec}: give NAME=DIR or FILE=DIR, or name the one pack of the site by NAME or --manifest"
                ));
            };
            if which.is_empty() || dir.is_empty() {
                return Err(format!("--pack {spec}: give NAME=DIR or FILE=DIR"));
            }
            let is_file = which.contains('/') || which.ends_with(".yaml") || which.ends_with(".yml");
            Ok(PackArgs {
                name: (!is_file).then(|| which.to_string()),
                manifest: is_file.then(|| PathBuf::from(which)),
                dir: PathBuf::from(dir),
                extends: None,
                base_pack: None,
            })
        })
        .collect()
}

/// The deadline `--deadline` names: a finite number of seconds above 0 that a duration holds.
/// Any other value is bad usage: the message is printed and the exit code (2) returned.
fn deadline(seconds: f64) -> Result<Duration, ExitCode> {
    match Duration::try_from_secs_f64(seconds) {
        Ok(deadline) if seconds > 0.0 => Ok(deadline),
        _ => {
            eprintln!(
                "metaspec: --deadline takes a number of seconds above 0 and at most {}",
                Duration::MAX.as_secs()
            );
            Err(ExitCode::from(2))
        }
    }
}

fn usage(why: NotRead) -> ExitCode {
    match why {
        NotRead::Usage(message) => eprintln!("metaspec: {message}"),
        NotRead::Refused(errors) => eprint!("{}", Report::refused(errors, Vec::new()).text()),
    }
    ExitCode::from(2)
}

fn main() -> ExitCode {
    match Cli::parse().command {
        Command::Pack {
            command: PackCommand::Check { pack, json },
        } => {
            let (report, _) = match pack.load() {
                Ok(loaded) => loaded,
                Err(why) => return usage(why),
            };
            if json {
                match serde_json::to_string_pretty(&report) {
                    Ok(text) => println!("{text}"),
                    Err(error) => {
                        eprintln!("metaspec: the report does not serialize: {error}");
                        return ExitCode::from(2);
                    }
                }
            } else {
                print!("{}", report.text());
            }
            if report.valid {
                ExitCode::SUCCESS
            } else {
                ExitCode::from(1)
            }
        }
        Command::Pack {
            command: PackCommand::Words { pack },
        } => {
            let (report, loaded) = match pack.load() {
                Ok(loaded) => loaded,
                Err(why) => return usage(why),
            };
            let Some(loaded) = loaded else {
                eprint!("{}", report.text());
                return ExitCode::from(1);
            };
            for (kind, word) in words::words(&loaded) {
                println!("{} {word}", kind.as_str());
            }
            ExitCode::SUCCESS
        }
        Command::Pack {
            command: PackCommand::Known,
        } => {
            for name in known::names() {
                println!("{name}");
            }
            ExitCode::SUCCESS
        }
        Command::Trust { pack } => trust(&pack),
        Command::Score {
            args,
            json,
            deadline,
            flags,
        } => {
            let deadline = match crate::deadline(deadline) {
                Ok(deadline) => deadline,
                Err(code) => return code,
            };
            let (pack, document) = match args.split("score") {
                Ok(split) => split,
                Err(why) => return usage(NotRead::Usage(why)),
            };
            let (report, loaded) = match pack.load() {
                Ok(loaded) => loaded,
                Err(why) => return usage(why),
            };
            let Some(loaded) = loaded else {
                eprint!("{}", report.text());
                return ExitCode::from(1);
            };
            score::run(&loaded, &document, json, deadline, &flags)
        }
        Command::Docs {
            command:
                DocsCommand::Build {
                    name,
                    manifest,
                    packs,
                    extends,
                    base_pack,
                    out,
                    check,
                    results,
                    deadline,
                },
        } => {
            let deadline = match crate::deadline(deadline) {
                Ok(deadline) => deadline,
                Err(code) => return code,
            };
            let started = Instant::now();
            let args = match site_packs(name, manifest, packs, extends, base_pack) {
                Ok(args) => args,
                Err(why) => return usage(NotRead::Usage(why)),
            };
            let mut loaded = Vec::new();
            for pack in &args {
                let (report, one) = match pack.load() {
                    Ok(one) => one,
                    Err(why) => return usage(why),
                };
                let Some(one) = one else {
                    eprint!("{}", report.text());
                    return ExitCode::from(1);
                };
                loaded.push(one);
            }
            docs::build(&loaded, &results, &out, check, deadline, started)
        }
        Command::Quality { command } => quality::run(command),
        Command::Search(args) => search::run(args),
        Command::Diff(args) => diff::run(args),
        Command::Render {
            pack,
            out,
            deadline,
            quality,
        } => {
            let deadline = match crate::deadline(deadline) {
                Ok(deadline) => deadline,
                Err(code) => return code,
            };
            let (report, loaded) = match pack.load() {
                Ok(loaded) => loaded,
                Err(why) => return usage(why),
            };
            let Some(loaded) = loaded else {
                eprint!("{}", report.text());
                return ExitCode::from(1);
            };
            let state = tool::state_dir();
            let rendered = render::build(&loaded, state.as_deref(), deadline);
            match render::write(&loaded, &rendered, &out) {
                Ok(lines) => {
                    for line in &lines {
                        println!("{line}");
                    }
                    let documents: usize = rendered
                        .classes
                        .iter()
                        .filter(|c| c.shape == metaspec_core::manifest::Shape::PartsLinks)
                        .map(|c| c.documents)
                        .sum();
                    let focus: usize = rendered
                        .classes
                        .iter()
                        .flat_map(|c| &c.pages)
                        .map(|p| p.focus.len())
                        .sum();
                    println!(
                        "render: {} page(s) for {documents} drawn document(s), {focus} focus page(s), and index.html",
                        lines.len()
                    );
                    if quality.is_empty() {
                        return ExitCode::SUCCESS;
                    }
                    match quality_page::write(&loaded, &rendered, &quality, &out) {
                        Ok(lines) => {
                            for line in &lines {
                                println!("{line}");
                            }
                            ExitCode::SUCCESS
                        }
                        Err(refusal) => {
                            eprintln!("metaspec: {}", refusal.message);
                            ExitCode::from(refusal.code)
                        }
                    }
                }
                Err(why) => {
                    eprintln!("metaspec: {why}");
                    ExitCode::from(1)
                }
            }
        }
    }
}

fn trust(args: &PackArgs) -> ExitCode {
    let manifest = match args.manifest() {
        Ok(manifest) => manifest,
        Err(NotRead::Refused(errors)) => {
            for e in errors {
                eprintln!("metaspec: {} {}: {}", e.code, e.subject, e.message);
            }
            return ExitCode::from(1);
        }
        Err(usage_error) => return usage(usage_error),
    };
    // An inherited tool is the base's `tool` section with the base directory it runs in; only
    // then is the base, and its directory (--base-pack), needed.
    let inherits_tool = manifest.tool.is_none()
        && match pack::base_manifest(&manifest, args.extends.as_deref()) {
            None => false,
            Some(Ok(base)) => base.tool.is_some(),
            Some(Err(e)) => {
                eprintln!("metaspec: {} {}: {}", e.code, e.subject, e.message);
                return ExitCode::from(1);
            }
        };
    let mut manifest = manifest;
    if inherits_tool || manifest.extends.is_none() {
        match pack::inherit(manifest.clone(), args.base()) {
            Ok(inheritance) => {
                for w in &inheritance.warnings {
                    eprintln!("metaspec: {} {}: {}", w.code, w.subject, w.message);
                }
                manifest.tool = inheritance.manifest.tool;
            }
            Err(errors) => {
                for e in errors {
                    eprintln!("metaspec: {} {}: {}", e.code, e.subject, e.message);
                }
                return ExitCode::from(1);
            }
        }
    }
    let Some(spec) = &manifest.tool else {
        eprintln!("metaspec: the manifest names no tool; there is nothing to trust");
        return ExitCode::from(1);
    };
    let Ok(root) = args.dir.canonicalize() else {
        eprintln!("metaspec: the pack directory does not exist");
        return ExitCode::from(1);
    };
    let Some(state) = tool::state_dir() else {
        eprintln!("metaspec: no state directory: set XDG_STATE_HOME or HOME");
        return ExitCode::from(1);
    };
    match tool::trust(&state, &root, spec) {
        Ok(digest) => {
            match (&spec.base_dir, &manifest.extends) {
                (Some(base_dir), Some(base)) => println!(
                    "trusted: {} runs `{}` ({digest}), the tool of the base pack {base} in {base_dir}",
                    manifest.pack,
                    spec.run.join(" ")
                ),
                _ => println!(
                    "trusted: {} runs `{}` ({digest})",
                    manifest.pack,
                    spec.run.join(" ")
                ),
            }
            ExitCode::SUCCESS
        }
        Err(why) => {
            eprintln!("metaspec: {why}");
            ExitCode::from(1)
        }
    }
}
