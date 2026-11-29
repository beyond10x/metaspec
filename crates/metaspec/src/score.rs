//! `metaspec score`: the score of one document of a pack (`metaspec-score/1`,
//! `metaspec_core::search::score`), printed as JSON or as text.

use crate::render::state_word;
use metaspec_core::pack::Pack;
use metaspec_core::search::score::{self, Direction, Score};
use metaspec_core::tool::{self, CheckState};
use std::process::ExitCode;
use std::time::Duration;

/// Scores `document` of a loaded pack and prints the score. Exit 0 when the document is scored,
/// 1 when the check did not answer, 2 when the document is refused.
pub fn run(pack: &Pack, document: &str, json: bool, deadline: Duration) -> ExitCode {
    let state = tool::state_dir();
    let s = match score::score(pack, document, state.as_deref(), deadline) {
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
/// the gated findings; then one line per KPI value, `kpi <id> <value> <direction>`, with ` gate`
/// for a KPI whose row gates.
pub fn text(s: &Score) -> String {
    let head = format!(
        "score: {} {}: check {}",
        s.pack,
        s.document,
        state_word(s.state)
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
    for k in s.kpis.iter().flatten() {
        let direction = match k.direction {
            Direction::Higher => "higher",
            Direction::Lower => "lower",
            Direction::Unordered => "none",
        };
        out.push_str(&format!("kpi {} {} {direction}", k.id, k.value));
        if k.gate {
            out.push_str(" gate");
        }
        out.push('\n');
    }
    out
}
