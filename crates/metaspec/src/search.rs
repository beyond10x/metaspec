//! `metaspec search`: a search over the marked values of one document of a pack
//! (`metaspec_core::search::run`), its result written as `metaspec-result/1`.

use crate::{NotRead, ScoreArgs, usage};
use clap::{Args, ValueEnum};
use metaspec_core::search::result;
use metaspec_core::search::run::{self, Options};
use metaspec_core::search::{beam, climb};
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
    /// Beam search from the original: each round scores the neighbours of every member of the
    /// beam not scored yet and keeps the front of them as the next beam, at most --beam-width,
    /// cut in the order of the stream of --seed; a round with no feasible candidate keeps the
    /// candidates ranked highest. Stops when a round has no candidate (no_better_neighbour), at
    /// the budget, at the time limit or when every point is scored.
    Beam,
}

/// The arguments of `metaspec search`.
#[derive(Args)]
pub struct SearchArgs {
    #[command(flatten)]
    args: ScoreArgs,
    /// How the search picks its candidates.
    #[arg(long, value_enum, default_value_t = Strategy::Enumerate)]
    strategy: Strategy,
    /// The number of candidates a beam keeps from round to round, at least 1; read by --strategy
    /// beam only and refused with any other strategy (exit 2) [default: 4]
    // No `default_value_t`: an absent flag must stay absent, so that it can be refused with
    // another strategy; the default is `beam::WIDTH`, and the help names it by hand.
    #[arg(long = "beam-width", value_name = "N",
          value_parser = clap::value_parser!(u64).range(1..))]
    beam_width: Option<u64>,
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
    /// With --simulate: a measured file inside the pack, relative to it, that the simulation of the
    /// baseline and of every candidate is compared with by the pack's compare
    /// (tool.verbs.compare). Each score holds the distance of each figure the compare answered; a
    /// compare that ended outside its exit codes lists that candidate failed. The front, best and
    /// the moves of hill_climb and beam then order by dominance over the distance (lower is
    /// better, over the figures both candidates compared), not the KPIs, and the result records
    /// order distance with the reference's path and digest. Refused without
    /// --simulate (exit 2), and with exit 1 without a compare adapter or outside the pack.
    #[arg(long, value_name = "FILE", requires = "simulate")]
    reference: Option<String>,
}

/// Runs the search and writes its result. Exit 0 when written, 1 when refused, 2 on bad usage.
pub fn run(args: SearchArgs) -> ExitCode {
    if args.beam_width.is_some() && args.strategy != Strategy::Beam {
        let strategy = args
            .strategy
            .to_possible_value()
            .map(|v| v.get_name().to_string())
            .unwrap_or_default();
        return usage(NotRead::Usage(format!(
            "--beam-width is read by --strategy beam only, not by --strategy {strategy}"
        )));
    }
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
        reference: args.reference.clone(),
    };
    let state = tool::state_dir();
    let searched = match args.strategy {
        Strategy::Enumerate => run::enumerate(&loaded, &document, state.as_deref(), &options),
        Strategy::HillClimb => {
            climb::hill_climb(&loaded, &document, state.as_deref(), &options).map(|c| c.result)
        }
        Strategy::Beam => beam::beam_search(
            &loaded,
            &document,
            state.as_deref(),
            &options,
            args.beam_width.unwrap_or(beam::WIDTH),
        )
        .map(|b| b.result),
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
