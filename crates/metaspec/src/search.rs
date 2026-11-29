//! `metaspec search`: a search over the marked values of one document of a pack
//! (`metaspec_core::search::run`), its result written as `metaspec-result/1`.

use crate::{NotRead, ScoreArgs, usage};
use clap::{Args, ValueEnum};
use metaspec_core::search::climb;
use metaspec_core::search::result;
use metaspec_core::search::run::{self, Options};
use metaspec_core::tool;
use std::path::PathBuf;
use std::process::ExitCode;

/// How the search picks its candidates.
#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum Strategy {
    /// Bounded enumeration of the points of the space.
    Enumerate,
    /// Hill climbing from the original: each step scores the neighbours of the current candidate
    /// (one marked place one value up or down) and moves to the first, in the order of the stream
    /// of --seed, that is better than it; stops when none is (no_better_neighbour), at the
    /// budget, at the time limit or when every point is scored.
    #[value(name = "hill_climb")]
    HillClimb,
}

/// The arguments of `metaspec search`.
#[derive(Args)]
pub struct SearchArgs {
    #[command(flatten)]
    args: ScoreArgs,
    /// How the search picks its candidates.
    #[arg(long, value_enum, default_value_t = Strategy::Enumerate)]
    strategy: Strategy,
    /// The number of candidates the search scores, at least 1.
    #[arg(long, value_name = "N", default_value_t = run::BUDGET,
          value_parser = clap::value_parser!(u64).range(1..))]
    budget: u64,
    /// Seconds the whole search may take, at least 1.
    #[arg(long = "time-limit", value_name = "SECONDS", default_value_t = run::TIME_LIMIT_SECONDS,
          value_parser = clap::value_parser!(u64).range(1..))]
    time_limit: u64,
    /// Seconds one run of the tool may take before it is killed, at least 1.
    #[arg(long, value_name = "SECONDS", default_value_t = run::DEADLINE_SECONDS,
          value_parser = clap::value_parser!(u64).range(1..))]
    deadline: u64,
    /// The seed of the search's random stream.
    #[arg(long, value_name = "N", default_value_t = 0)]
    seed: u64,
    /// The file the result is written to; stdout without it.
    #[arg(long, value_name = "FILE")]
    out: Option<PathBuf>,
    /// Score the baseline and every candidate with the KPI values of the pack's simulation
    /// (tool.verbs.simulate) as well: one check run and one simulate run each, a KPI both
    /// answered taking the simulated value. Validity and findings still come from the check; a
    /// candidate whose simulation was killed at the deadline is listed timed_out with them and no
    /// KPI values. A manifest without a simulate adapter refuses the flag with exit 1.
    #[arg(long)]
    simulate: bool,
}

/// Runs the search and writes its result. Exit 0 when written, 1 when refused, 2 on bad usage.
pub fn run(args: SearchArgs) -> ExitCode {
    let (pack, document) = match args.args.split("search") {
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
    let options = Options {
        budget: args.budget,
        time_limit_seconds: args.time_limit,
        deadline_seconds: args.deadline,
        seed: args.seed,
        simulate: args.simulate,
    };
    let state = tool::state_dir();
    let searched = match args.strategy {
        Strategy::Enumerate => run::enumerate(&loaded, &document, state.as_deref(), &options),
        Strategy::HillClimb => {
            climb::hill_climb(&loaded, &document, state.as_deref(), &options).map(|c| c.result)
        }
    };
    let found = match searched {
        Ok(found) => found,
        Err(why) => {
            eprintln!("metaspec: {why}");
            return ExitCode::from(1);
        }
    };
    let text = match result::write(&found) {
        Ok(text) => text,
        Err(issues) => {
            for i in issues {
                eprintln!("metaspec: {} {}: {}", i.code, i.subject, i.message);
            }
            return ExitCode::from(1);
        }
    };
    match &args.out {
        Some(path) => {
            if let Err(e) = std::fs::write(path, text) {
                eprintln!("metaspec: {} cannot be written: {e}", path.display());
                return ExitCode::from(1);
            }
        }
        None => print!("{text}"),
    }
    ExitCode::SUCCESS
}
