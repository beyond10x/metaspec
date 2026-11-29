//! `metaspec score`: the score of one document of a pack (`metaspec-score/1`,
//! `metaspec_core::search::score`, with `--simulate` `metaspec_core::search::simulate`), printed
//! as JSON or as text.

use crate::render::state_word;
use clap::Args;
use metaspec_core::pack::Pack;
use metaspec_core::search::score::{self, Direction, Score, Source};
use metaspec_core::search::simulate;
use metaspec_core::tool::{self, CheckState};
use std::process::ExitCode;
use std::time::Duration;

/// The flags of `metaspec score` beside the pack, the document, --json and --deadline.
#[derive(Args)]
pub struct Flags {
    /// Take the KPI values from the pack's simulation (tool.verbs.simulate) as well: it runs
    /// after the check answered, under the same deadline, and a KPI both answered takes the
    /// simulated value. Validity and findings still come from the check. Each KPI names its
    /// source. A manifest without a simulate adapter refuses the flag with exit 1.
    #[arg(long)]
    pub simulate: bool,
    /// With --simulate: a measured file inside the pack, relative to it, that the simulation is
    /// compared with by the pack's compare (tool.verbs.compare) after it answered. The score
    /// holds the distance of each figure the compare answered; a compare that ended outside its
    /// exit codes leaves the score failed. Refused without --simulate (exit 2), without a compare
    /// adapter (exit 1) and outside the pack (exit 2).
    #[arg(long, value_name = "FILE", requires = "simulate")]
    pub reference: Option<String>,
}

/// Scores `document` of a loaded pack and prints the score. Exit 0 when the document is scored,
/// 1 when the check (or the simulation, or the compare) did not answer, or `simulate` or
/// `reference` is asked of a manifest without its adapter, 2 when the document or the reference
/// is refused.
pub fn run(pack: &Pack, document: &str, json: bool, deadline: Duration, flags: &Flags) -> ExitCode {
    let state = tool::state_dir();
    let declared = pack
        .manifest
        .tool
        .as_ref()
        .is_some_and(|t| t.verbs.simulate.is_some());
    if flags.simulate && !declared {
        eprintln!(
            "metaspec: the manifest of {} declares no simulate adapter; --simulate takes the KPI values from the pack's simulation",
            pack.manifest.pack
        );
        return ExitCode::from(1);
    }
    let compares = pack
        .manifest
        .tool
        .as_ref()
        .is_some_and(|t| t.verbs.compare.is_some());
    if flags.reference.is_some() && !compares {
        eprintln!(
            "metaspec: the manifest of {} declares no compare adapter; --reference compares the simulation with the reference through the pack's compare",
            pack.manifest.pack
        );
        return ExitCode::from(1);
    }
    let scored = if flags.simulate {
        simulate::score_with(
            pack,
            document,
            flags.reference.as_deref(),
            state.as_deref(),
            deadline,
        )
    } else {
        score::score(pack, document, state.as_deref(), deadline)
    };
    let s = match scored {
        Ok(s) => s,
        Err(why) => {
            eprintln!("metaspec: {why}");
            return ExitCode::from(2);
        }
    };
    if json {
        match serde_json::to_string_pretty(&s) {
            Ok(text) => println!("{text}"),
            Err(error) => {
                eprintln!("metaspec: the score does not serialize: {error}");
                return ExitCode::from(1);
            }
        }
    } else {
        print!("{}", text(&s));
    }
    if s.state == CheckState::Ran {
        ExitCode::SUCCESS
    } else {
        ExitCode::from(1)
    }
}

/// The score as text: one line with the state of the check and, when it ran, the validity and
/// the gated findings; with a simulation that did not answer, one line with its state; then one
/// line per KPI value, `kpi <id> <value> <direction>`, with ` gate` for a KPI whose row gates
/// and ` simulate` for a simulated value; then one line per figure, `figure <id> of <axis>
/// <subject> <value> <direction>` (its written name, [`score::Key::name`]), with ` gate` for a
/// figure whose row gates; then one line per figure of the compare with a reference, `distance
/// <group> [<subject>] <id> <distance> <verdict>`, `not comparable` in place of the distance and
/// `: <reason>` after the verdict for a figure the tool did not compare.
pub fn text(s: &Score) -> String {
    let check = if s.findings.is_some() {
        CheckState::Ran
    } else {
        s.state
    };
    let head = format!(
        "score: {} {}: check {}",
        s.pack,
        s.document,
        state_word(check)
    );
    let Some(findings) = &s.findings else {
        return format!("{head}: {}\n", s.message.as_deref().unwrap_or(""));
    };
    let mut out = format!(
        "{head}, {}, {} gated of {} finding(s)\n",
        if findings.valid { "valid" } else { "invalid" },
        s.gated.unwrap_or(0),
        findings.findings.len()
    );
    if s.state != CheckState::Ran {
        out.push_str(&format!(
            "simulate {}: {}\n",
            state_word(s.state),
            s.message.as_deref().unwrap_or("")
        ));
    }
    let word = |d: Direction| match d {
        Direction::Higher => "higher",
        Direction::Lower => "lower",
        Direction::Unordered => "none",
    };
    for k in s.kpis.iter().flatten() {
        let direction = word(k.direction);
        out.push_str(&format!("kpi {} {} {direction}", k.id, k.value));
        if k.gate {
            out.push_str(" gate");
        }
        if k.source == Some(Source::Simulate) {
            out.push_str(" simulate");
        }
        out.push('\n');
    }
    for f in s.figures.iter().flatten() {
        out.push_str(&format!(
            "figure {} {} {}",
            f.name(),
            f.value,
            word(f.direction)
        ));
        if f.gate {
            out.push_str(" gate");
        }
        out.push('\n');
    }
    for d in s.distance.iter().flatten() {
        let of = d
            .subject
            .as_deref()
            .map_or(String::new(), |s| format!(" {s}"));
        out.push_str(&format!("distance {}{of} {}", d.group, d.id));
        match &d.distance {
            Some(distance) => out.push_str(&format!(" {distance}")),
            None => out.push_str(" not comparable"),
        }
        out.push_str(&format!(" {}", d.verdict));
        if let Some(reason) = &d.reason {
            out.push_str(&format!(": {reason}"));
        }
        out.push('\n');
    }
    out
}
