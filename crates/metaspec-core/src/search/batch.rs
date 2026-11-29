//! The batch of a search (`story:search-batch-scoring`): when the manifest declares a `batch`
//! for `check`, or with [`Options::simulate`](crate::search::run::Options) for `simulate`, the
//! candidates are scored in groups, one run of the pack's tool per verb scoring up to that
//! verb's `limit` of them. A verb without a batch still runs once per candidate. A candidate
//! has the score it has when scored alone; only `runs` differs.
//!
//! A batch killed at its deadline lists every candidate of it as `timed_out`; one cut by the
//! time limit says so for each in the fixed message and stops the search. A batch whose run
//! failed lists every candidate of it as `failed`, and the search goes on.

use crate::manifest::{BATCH_LIMIT_MAX, Batch};
use crate::search::run::{Run, Scored};
use crate::search::score::{self, Score};
use crate::search::space::{Candidate, Written};
use crate::tool::{self, CheckState};

/// The number of candidates of one group: the largest `limit` of the batches the search uses,
/// 1 when it uses none.
pub(crate) fn group_size(run: &Run) -> usize {
    let Some(tool) = run.pack.manifest.tool.as_ref() else {
        return 1;
    };
    let check = check_batch_of(run);
    let simulate = tool
        .verbs
        .simulate
        .as_ref()
        .filter(|_| run.options.simulate)
        .and_then(|s| s.batch.as_ref());
    [check, simulate]
        .into_iter()
        .flatten()
        .map(limit_of)
        .max()
        .unwrap_or(1)
}

/// The limit of a batch as a count, between 1 and [`BATCH_LIMIT_MAX`] whatever a manifest built
/// in code holds.
fn limit_of(batch: &Batch) -> usize {
    usize::try_from(batch.limit.clamp(1, BATCH_LIMIT_MAX)).unwrap_or(1)
}

/// The batch of `check` the search uses: none without one, and none when the class of the
/// document names arguments of its own (`classes` of the check adapter), which a batch run
/// does not take.
fn check_batch_of<'a>(run: &Run<'a>) -> Option<&'a Batch> {
    let check = run.pack.manifest.tool.as_ref()?.verbs.check.as_ref()?;
    if check.classes.contains_key(&run.class.class) {
        return None;
    }
    check.batch.as_ref()
}

/// The batch limit of `check`, or none when the search uses no batch of it.
fn check_limit(run: &Run) -> Option<usize> {
    check_batch_of(run).map(limit_of)
}

/// The batch limit of `simulate`, or none without a batch.
fn simulate_limit(run: &Run) -> Option<usize> {
    let tool = run.pack.manifest.tool.as_ref()?;
    let batch = tool.verbs.simulate.as_ref()?.batch.as_ref()?;
    Some(limit_of(batch))
}

/// Scores `points` in the given order in groups of up to `size` candidates, as
/// [`crate::search::run::score_points`] scores them one by one: a group never holds more
/// candidates than the budget left, and no group starts once the budget is used or the time
/// limit passed. A point past the last of the space is passed over.
pub(crate) fn score_points(run: &mut Run, points: &[u64], size: usize) -> Vec<Scored> {
    let mut out = Vec::new();
    let mut rest = points.iter();
    loop {
        if run.deadline_hit || run.scored >= run.options.budget {
            break;
        }
        let room = usize::try_from(run.options.budget - run.scored)
            .unwrap_or(usize::MAX)
            .min(size);
        let mut group = Vec::new();
        while group.len() < room {
            let Some(&point) = rest.next() else { break };
            if let Some(candidate) = run.space.candidate(point) {
                group.push((point, candidate));
            }
        }
        if group.is_empty() {
            break;
        }
        if run.next_deadline().is_none() {
            run.deadline_hit = true;
            break;
        }
        let scored = score_group(run, group);
        run.scored += scored.len() as u64;
        out.extend(scored);
    }
    out
}

/// Whether the time limit leaves the next run no time: it passed, or cut an earlier run. Sets
/// `deadline_hit` when so.
fn no_time(run: &mut Run) -> bool {
    if run.deadline_hit || run.next_deadline().is_none() {
        run.deadline_hit = true;
    }
    run.deadline_hit
}

/// Scores one group: each candidate written, then the checks (one batch run per `limit` of
/// `check`, or one run each), then with a simulation the simulations of the candidates whose
/// check answered (likewise). A candidate whose check or simulation the time limit left no run
/// for is not scored, nor any after it, as a search one by one would not reach it.
fn score_group(run: &mut Run, group: Vec<(u64, Candidate)>) -> Vec<Scored> {
    let written: Vec<Result<Written, String>> = group
        .iter()
        .map(|(_, c)| {
            c.write_beside(run.state, &run.document, Some(&run.pack.root))
                .map_err(|e| format!("the candidate cannot be written: {e}"))
        })
        .collect();
    let files: Vec<Option<String>> = written
        .iter()
        .map(|w| {
            w.as_ref()
                .ok()
                .map(|w| w.path().to_string_lossy().into_owned())
        })
        .collect();
    let mut scores: Vec<Option<Score>> = written
        .iter()
        .map(|w| match w {
            Ok(_) => None,
            Err(why) => Some(score::of_check(
                run.pack,
                &run.document,
                tool::Check {
                    state: CheckState::Failed,
                    message: Some(why.clone()),
                    result: None,
                },
            )),
        })
        .collect();
    let to_check: Vec<usize> = (0..group.len()).filter(|&i| files[i].is_some()).collect();
    match check_limit(run) {
        Some(limit) => {
            for chunk in to_check.chunks(limit) {
                if run.deadline_hit {
                    break;
                }
                let Some((deadline, limited)) = run.next_deadline() else {
                    run.deadline_hit = true;
                    break;
                };
                let batch: Vec<(&str, &serde_json::Value)> = chunk
                    .iter()
                    .map(|&i| (files[i].as_deref().unwrap_or(""), &group[i].1.document))
                    .collect();
                let checked = run.check_batch(&batch, deadline, limited);
                for (&i, score) in chunk.iter().zip(checked) {
                    scores[i] = Some(score);
                }
            }
        }
        None => {
            for &i in &to_check {
                if run.deadline_hit {
                    break;
                }
                let Some((deadline, limited)) = run.next_deadline() else {
                    run.deadline_hit = true;
                    break;
                };
                let file = files[i].as_deref().unwrap_or("");
                scores[i] = Some(run.check_only(file, &group[i].1.document, deadline, limited));
            }
        }
    }
    // The candidates up to the first one left unchecked.
    let kept = scores.iter().take_while(|s| s.is_some()).count();
    let mut scores: Vec<Score> = scores.into_iter().take(kept).flatten().collect();
    if run.options.simulate {
        let answered: Vec<usize> = (0..kept)
            .filter(|&i| files[i].is_some() && scores[i].state == CheckState::Ran)
            .collect();
        // The first candidate whose simulation the time limit leaves no run: the time limit
        // passed, or cut an earlier run. The group is cut there, as a search one by one stops.
        let mut cut = None;
        match simulate_limit(run) {
            Some(limit) => {
                for chunk in answered.chunks(limit) {
                    if no_time(run) {
                        cut = Some(chunk[0]);
                        break;
                    }
                    let batch: Vec<(&str, Score)> = chunk
                        .iter()
                        .map(|&i| (files[i].as_deref().unwrap_or(""), scores[i].clone()))
                        .collect();
                    let joined = run.simulate_batch(batch);
                    for (&i, score) in chunk.iter().zip(joined) {
                        scores[i] = score;
                    }
                }
            }
            None => {
                for &i in &answered {
                    if no_time(run) {
                        cut = Some(i);
                        break;
                    }
                    let file = files[i].as_deref().unwrap_or("");
                    scores[i] = run.simulate_after(file, scores[i].clone());
                }
            }
        }
        if let Some(i) = cut {
            scores.truncate(i);
        }
    }
    drop(written);
    group
        .into_iter()
        .zip(scores)
        .map(|((point, candidate), score)| Scored {
            point,
            edits: candidate.edits,
            score,
        })
        .collect()
}
