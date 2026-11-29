//! The score of one document with the KPI values of the pack's simulation (`tool.verbs.simulate`,
//! `metaspec score --simulate` and `metaspec search --simulate`). metaspec simulates nothing: the
//! pack's tool answers, read by the manifest's simulate adapter.
//!
//! Validity and findings still come from `check`. The simulation runs only after the check
//! answered; its KPI values join the check's, a KPI id both answered taking the simulated value,
//! and every KPI of the score names its `source`. A simulation that did not answer leaves the
//! score in its state, with the check's validity and findings and no KPI values.
//!
//! With a reference (`--reference`), the simulation of a document that answered is then compared
//! with the reference by the pack's tool (`tool.verbs.compare`), and the score holds the distance
//! of each figure the compare answered ([`with_distance`]).

use crate::pack::Pack;
use crate::paths::{relative_inside, resolved_inside, shown};
use crate::search::score::{self, Score, Source};
use crate::tool::{self, CheckState, Comparison, Simulation};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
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

/// Scores one document as [`score`] does and, with `reference` (a path inside the pack), compares
/// its simulation with the reference when it answered ([`tool::compare`], the answer written
/// into a scratch directory of the state directory) and joins the distances ([`with_distance`]).
/// A reference that is no file inside the pack, or a manifest without a compare adapter, is
/// refused before any run. Without `reference` it is [`score`].
pub fn score_with(
    pack: &Pack,
    document: &str,
    reference: Option<&str>,
    state: Option<&Path>,
    deadline: Duration,
) -> Result<Score, String> {
    let Some(reference) = reference else {
        return score(pack, document, state, deadline);
    };
    let reference = reference_of(pack, reference)?;
    let checked = score::score(pack, document, state, deadline)?;
    if checked.state != CheckState::Ran {
        return Ok(checked);
    }
    let mut simulation = tool::simulate(pack, &checked.document, state, deadline);
    let answer = simulation.answer.take();
    let joined = join(pack, checked, simulation);
    let (Some(answer), Some(state)) = (answer.filter(|_| joined.state == CheckState::Ran), state)
    else {
        return Ok(joined);
    };
    let scratch = Scratch::new(state).map_err(|e| {
        format!(
            "a scratch directory cannot be made in {}: {e}",
            state.display()
        )
    })?;
    let comparison = tool::compare(
        pack,
        &reference,
        &answer,
        scratch.path(),
        Some(state),
        deadline,
    );
    Ok(with_distance(joined, comparison))
}

/// The path of a reference relative to the pack, with forward slashes, or why it is refused: a
/// manifest without a compare adapter, a path that leaves the pack (links followed), or one that
/// names no file.
pub fn reference_of(pack: &Pack, reference: &str) -> Result<String, String> {
    if !pack
        .manifest
        .tool
        .as_ref()
        .is_some_and(|t| t.verbs.compare.is_some())
    {
        return Err(format!(
            "the manifest of {} declares no compare adapter; --reference compares each simulation with the reference through the pack's compare",
            pack.manifest.pack
        ));
    }
    relative_inside(reference).map_err(|why| format!("the reference is refused: {why}"))?;
    let resolved = resolved_inside(&pack.root, &pack.root.join(reference))
        .map_err(|_| format!("the reference is refused: {reference} is no file inside the pack"))?;
    if !resolved.is_file() {
        return Err(format!(
            "the reference is refused: {reference} is no file inside the pack"
        ));
    }
    Ok(shown(&pack.root, &resolved))
}

/// A score whose simulation answered, joined with the compare of that simulation with a
/// reference. A score that did not run is returned as it is. A compare that answered gives the
/// score its `distance`; one that did not gives the score its state and message, keeps the
/// check's validity, gated count and findings, and takes away the KPI values and figures, as a
/// simulation that did not answer does ([`join`]).
pub fn with_distance(mut scored: Score, comparison: Comparison) -> Score {
    if scored.state != CheckState::Ran {
        return scored;
    }
    match comparison
        .distances
        .filter(|_| comparison.state == CheckState::Ran)
    {
        Some(distances) => scored.distance = Some(distances),
        None => {
            scored.state = comparison.state;
            scored.message = Some(
                comparison
                    .message
                    .unwrap_or_else(|| String::from("the compare gave no answer")),
            );
            scored.kpis = None;
            scored.figures = None;
        }
    }
    scored
}

/// A new directory under `<state>/compare/`, removed with everything in it when dropped.
pub(crate) struct Scratch {
    dir: PathBuf,
}

impl Scratch {
    pub(crate) fn new(state: &Path) -> std::io::Result<Scratch> {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let base = state.join("compare");
        std::fs::create_dir_all(&base)?;
        loop {
            let n = NEXT.fetch_add(1, Ordering::Relaxed);
            let dir = base.join(format!("{}-{n}", std::process::id()));
            match std::fs::create_dir(&dir) {
                Ok(()) => return Ok(Scratch { dir }),
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
                Err(e) => return Err(e),
            }
        }
    }

    pub(crate) fn path(&self) -> &Path {
        &self.dir
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.dir);
    }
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
