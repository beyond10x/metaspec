//! Hill climbing (`story:search-hill-climb`): the original document is the current candidate.
//! Each step scores the neighbours of the current candidate ([`neighbours::of`]) not scored yet,
//! in ascending point order, through [`run::score_points`], the one scoring path of every
//! strategy; puts the neighbours of the current candidate in the order of [`rng::shuffle`] on
//! the run's stream; and takes the first that [`order::better`] ranks above the current
//! candidate as its move. Then [`run::stop_reason`] decides whether the search stops; a move is
//! made only when it does not. A point is scored once; every scored point is a variant, in the
//! order scored. The order is that of the run ([`Run::order`], [`order::better_by`]): with a
//! reference, dominance over the distance (`story:reference-ranking`). A move goes only to a
//! point not on the path so far: dominance on distance is not transitive and could lead round a
//! ring of points scored before (D310); in the order by the KPIs, which is transitive, no point
//! of the path is ever better than the current candidate, so the rule changes nothing there.

use crate::pack::Pack;
use crate::search::neighbours;
use crate::search::order;
use crate::search::result::{SearchResult, Strategy};
use crate::search::rng;
use crate::search::run::{self, Options, Run};
use crate::search::score::{self, Score};
use std::collections::HashMap;
use std::path::Path;

/// A finished climb.
#[derive(Debug, Clone, PartialEq)]
pub struct Climb {
    /// The result, `strategy` `hill_climb`.
    pub result: SearchResult,
    /// The current candidate from the start, point 0, through each move.
    pub path: Vec<u64>,
}

/// Hill climbing over `document` (a path inside the pack), refused as [`Run::start`] refuses.
pub fn hill_climb(
    pack: &Pack,
    document: &str,
    state: Option<&Path>,
    options: &Options,
) -> Result<Climb, String> {
    let mut run = Run::start(pack, document, state, options)?;
    let baseline = run.baseline();
    // The score of each scored point with its gate test against the baseline, as ranked.
    let mut known: HashMap<u64, Score> = HashMap::from([(0, baseline.clone())]);
    let mut scored = Vec::new();
    let mut path = vec![0];
    let at = |n: u64| usize::try_from(n).unwrap_or(usize::MAX);
    let reason = loop {
        let current = *path.last().expect("the path starts at the original");
        let around = neighbours::of(&run.space, current);
        let fresh: Vec<u64> = around
            .iter()
            .copied()
            .filter(|p| !known.contains_key(p))
            .collect();
        for s in run::score_points(&mut run, &fresh) {
            let mut judged = s.score.clone();
            score::gate(&baseline, &mut judged);
            known.insert(s.point, judged);
            scored.push(s);
        }
        let mut ordered: Vec<u64> = around
            .into_iter()
            .filter(|p| known.contains_key(p))
            .collect();
        run.drew |= ordered.len() > 1;
        rng::shuffle(&mut run.rng, &mut ordered);
        let by = run.order();
        let next = ordered
            .into_iter()
            .find(|p| !path.contains(p) && order::better_by(by, &known[p], &known[&current]));
        if let Some(reason) = run::stop_reason(
            run.deadline_hit,
            at(run.scored),
            at(options.budget),
            next.is_some(),
            at(run.unscored()),
        ) {
            break reason;
        }
        path.push(next.expect("a step without a move stops"));
    };
    let mut result = run.result(baseline, scored, reason);
    result.strategy = Some(Strategy::HillClimb);
    Ok(Climb { result, path })
}
