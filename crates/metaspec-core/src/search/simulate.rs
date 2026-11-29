//! The score of one document with the KPI values of the pack's simulation (`tool.verbs.simulate`,
//! `metaspec score --simulate` and `metaspec search --simulate`). metaspec simulates nothing: the
//! pack's tool answers, read by the manifest's simulate adapter.
//!
//! Validity and findings still come from `check`. The simulation runs only after the check
//! answered; its KPI values join the check's, a KPI id both answered taking the simulated value,
//! and every KPI of the score names its `source`. A simulation that did not answer leaves the
//! score in its state, with the check's validity and findings and no KPI values.

use crate::pack::Pack;
use crate::search::score::{self, Score, Source};
use crate::tool::{self, CheckState, Simulation};
use std::collections::BTreeMap;
use std::path::Path;
use std::time::Duration;

/// Scores one document of a loaded pack as [`score::score`] does, then simulates it when the
/// check answered, each run under `deadline`, and joins the two ([`join`]).
pub fn score(
    pack: &Pack,
    document: &str,
    state: Option<&Path>,
    deadline: Duration,
) -> Result<Score, String> {
    let checked = score::score(pack, document, state, deadline)?;
    if checked.state != CheckState::Ran {
        return Ok(checked);
    }
    let simulation = tool::simulate(pack, &checked.document, state, deadline);
    Ok(join(pack, checked, simulation))
}

/// The score of a check joined with the simulation of the same document. A score whose check
/// did not run is returned as it is. A simulation that answered gives each KPI its source: the
/// simulated values, with their values per part, replace or join the check's; an id the manifest
/// lists in `counts` is left out with its values per part ([`score::is_count`]); its values per
/// subject of each axis of the adapter's `subjects` are the score's `figures`, none when it
/// answered none. One that did not answer gives the score its state and message, keeps the
/// check's validity, gated count and findings, and takes away the KPI values.
pub fn join(pack: &Pack, mut checked: Score, simulation: Simulation) -> Score {
    if checked.state != CheckState::Ran {
        return checked;
    }
    let Some(values) = simulation
        .values
        .filter(|_| simulation.state == CheckState::Ran)
    else {
        checked.state = simulation.state;
        checked.message = Some(
            simulation
                .message
                .unwrap_or_else(|| String::from("the simulation gave no answer")),
        );
        checked.kpis = None;
        checked.figures = None;
        return checked;
    };
    let mut kpis: BTreeMap<String, score::KpiScore> = checked
        .kpis
        .take()
        .into_iter()
        .flatten()
        .map(|mut k| {
            k.source = Some(Source::Check);
            (k.id.clone(), k)
        })
        .collect();
    for (id, value) in values
        .kpis
        .iter()
        .filter(|(id, _)| !score::is_count(pack, id))
    {
        let mut k = score::kpi(pack, id, value);
        k.source = Some(Source::Simulate);
        let parts: BTreeMap<String, serde_json::Number> = values
            .per_part
            .iter()
            .filter_map(|(part, m)| m.get(id).map(|n| (part.clone(), n.clone())))
            .collect();
        k.per_part = (!parts.is_empty()).then_some(parts);
        kpis.insert(id.clone(), k);
    }
    checked.kpis = Some(kpis.into_values().collect());
    let figures: Vec<score::FigureScore> = values
        .figures
        .iter()
        .flat_map(|(axis, subjects)| {
            subjects.iter().flat_map(move |(subject, m)| {
                m.iter()
                    .filter(|(id, _)| !score::is_count(pack, id))
                    .map(move |(id, value)| score::figure(pack, axis, subject, id, value))
            })
        })
        .collect();
    checked.figures = (!figures.is_empty()).then_some(figures);
    checked
}
