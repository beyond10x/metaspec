//! One search run over a marked document (see `architecture-decision-record:shared-search`):
//! the baseline, then candidates of its [`Space`], each scored by one `check` run of the pack's
//! tool (and, with [`Options::simulate`], one `simulate` run) under the budget, the time limit
//! of the whole search and the deadline of one run, and the result, `metaspec-result/1`.
//!
//! [`score_points`] scores a list of points; every strategy scores through it. [`stop_reason`]
//! decides when a search stops; a strategy calls it after each step and decides no stop itself.
//! [`enumerate`] is bounded enumeration: the points from 1 up, or, when there are more of them
//! than the budget, a sample of them drawn by the run's stream ([`crate::search::rng`]).

use crate::graph;
use crate::manifest::{DocumentClass, Shape};
use crate::pack::Pack;
use crate::paths::{relative_inside, resolved_inside, shown};
use crate::search::batch;
use crate::search::order::{self, Order};
use crate::search::result::{self, Baseline, Patch, SearchResult, Step, Stop, Variant, Verb};
use crate::search::rng::{Rng, Sample};
use crate::search::score::{self, Score};
use crate::search::simulate;
use crate::search::space::Space;
use crate::tool::{self, CheckState, Simulation};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::path::Path;
use std::time::{Duration, Instant};

/// The number of candidates a search scores when none is given.
pub const BUDGET: u64 = 50;

/// The wall clock of a whole search, in seconds, when none is given.
pub const TIME_LIMIT_SECONDS: u64 = 300;

/// The deadline of one tool run, in seconds, when none is given: that of `render`.
pub const DEADLINE_SECONDS: u64 = tool::DEADLINE.as_secs();

/// Why a search stopped, the member `stop.reason` of `metaspec-result/1`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StopReason {
    /// The time limit of the search passed.
    Deadline,
    /// The budget is used.
    Budget,
    /// The step made no move and points are left unscored.
    NoBetterNeighbour,
    /// Every point is scored.
    Exhausted,
}

impl StopReason {
    /// The word of the result schema.
    pub fn word(self) -> String {
        serde_json::to_value(self)
            .ok()
            .and_then(|v| v.as_str().map(String::from))
            .expect("a stop reason is a word")
    }
}

/// Whether a search stops after a step, and why: `Deadline` when the time limit passed; else
/// `Budget` when `scored` (the scored candidates, the baseline not counted) reached `budget`;
/// else `NoBetterNeighbour` when the step made no move and `unscored` points are left; else
/// `Exhausted` when no point is left; else none, and the search goes on. `unscored` is the space
/// size, less the baseline, less `scored`. A strategy without steps passes `moved` true.
pub fn stop_reason(
    deadline_hit: bool,
    scored: usize,
    budget: usize,
    moved: bool,
    unscored: usize,
) -> Option<StopReason> {
    if deadline_hit {
        Some(StopReason::Deadline)
    } else if scored >= budget {
        Some(StopReason::Budget)
    } else if !moved && unscored > 0 {
        Some(StopReason::NoBetterNeighbour)
    } else if unscored == 0 {
        Some(StopReason::Exhausted)
    } else {
        None
    }
}

/// The bounds and the seed of a search.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Options {
    /// The number of candidates the search may score, at least 1.
    pub budget: u64,
    /// The wall clock of the whole search, in seconds, at least 1.
    pub time_limit_seconds: u64,
    /// The deadline of one tool run, in seconds, at least 1.
    pub deadline_seconds: u64,
    /// The state of the run's stream at its start.
    pub seed: u64,
    /// Whether each document is scored with the KPI values of the pack's simulation
    /// ([`crate::search::simulate`]): one `check` run and one `simulate` run each.
    pub simulate: bool,
    /// With [`Options::simulate`], a path inside the pack the simulation of each document is
    /// compared with by the pack's compare ([`crate::search::simulate::with_distance`]): one
    /// `compare` run more for each document whose simulation answered.
    pub reference: Option<String>,
}

impl Default for Options {
    fn default() -> Options {
        Options {
            budget: BUDGET,
            time_limit_seconds: TIME_LIMIT_SECONDS,
            deadline_seconds: DEADLINE_SECONDS,
            seed: 0,
            simulate: false,
            reference: None,
        }
    }
}

/// A search in progress over one document.
pub struct Run<'a> {
    pub(crate) pack: &'a Pack,
    pub(crate) state: &'a Path,
    pub(crate) class: &'a DocumentClass,
    /// The path of the document inside the pack.
    pub(crate) document: String,
    /// The document as read.
    original: Value,
    /// `sha256:` and the digest of the document as read.
    digest: String,
    /// With [`Options::reference`], `sha256:` and the digest of the reference as read.
    reference_digest: Option<String>,
    pub space: Space,
    pub options: Options,
    started: Instant,
    /// The tool runs so far, the baseline's included.
    pub runs: u64,
    /// The candidates scored so far, the baseline not counted.
    pub scored: u64,
    /// Whether the time limit of the search passed.
    pub deadline_hit: bool,
    /// The one stream of the run.
    pub rng: Rng,
    /// Whether the search draws from the stream; a result of a search that draws none writes
    /// `seed` null.
    pub drew: bool,
}

/// One scored candidate.
#[derive(Debug, Clone, PartialEq)]
pub struct Scored {
    pub point: u64,
    /// The edits from the original document.
    pub edits: Patch,
    /// The score, without verdicts.
    pub score: Score,
}

impl<'a> Run<'a> {
    /// Starts a search of `document` (a path inside the pack): refused when the manifest has no
    /// `check` adapter (or, with [`Options::simulate`], no `simulate` adapter), the pack's tool is not trusted in `state`, the document is no
    /// `parts-links/1` document of the pack or it has no marked place. The clock starts here.
    pub fn start(
        pack: &'a Pack,
        document: &str,
        state: Option<&'a Path>,
        options: &Options,
    ) -> Result<Run<'a>, String> {
        if options.budget == 0 || options.time_limit_seconds == 0 || options.deadline_seconds == 0 {
            return Err(String::from(
                "the budget, the time limit and the deadline are each at least 1",
            ));
        }
        let Some(tool) = pack
            .manifest
            .tool
            .as_ref()
            .filter(|t| t.verbs.check.is_some())
        else {
            return Err(format!(
                "the manifest of {} has no check adapter; a search scores each candidate with the pack's check",
                pack.manifest.pack
            ));
        };
        if options.simulate && tool.verbs.simulate.is_none() {
            return Err(format!(
                "the manifest of {} declares no simulate adapter; --simulate scores each candidate with the pack's simulation",
                pack.manifest.pack
            ));
        }
        let reference = match &options.reference {
            None => None,
            Some(_) if !options.simulate => {
                return Err(String::from(
                    "--reference compares the simulation of each candidate; it needs --simulate",
                ));
            }
            Some(reference) => Some(simulate::reference_of(pack, reference)?),
        };
        let reference_digest = match &reference {
            None => None,
            Some(reference) => {
                let bytes = std::fs::read(pack.root.join(reference))
                    .map_err(|e| format!("the reference {reference} cannot be read: {e}"))?;
                Some(result::digest(&bytes))
            }
        };
        let Some(state) = state.filter(|s| tool::trusted(s, &pack.root, tool)) else {
            return Err(format!(
                "the tool of {} is not trusted; metaspec trust trusts it",
                pack.manifest.pack
            ));
        };
        let path = relative_inside(document)
            .and_then(|()| resolved_inside(&pack.root, &pack.root.join(document)))
            .map(|resolved| shown(&pack.root, &resolved))
            .unwrap_or_else(|_| document.to_string());
        let found = pack
            .manifest
            .documents
            .iter()
            .zip(&pack.documents)
            .filter(|(class, _)| class.shape == Shape::PartsLinks)
            .find_map(|(class, documents)| {
                let value = documents.iter().find(|d| d.path == path)?.value.as_ref()?;
                Some((class, value))
            });
        let Some((class, original)) = found else {
            return Err(format!(
                "{document} is no parts-links/1 document of {}",
                pack.manifest.pack
            ));
        };
        let bytes = std::fs::read(pack.root.join(&path))
            .map_err(|e| format!("{document} cannot be read: {e}"))?;
        let blocks = pack.manifest.blocks();
        let space = Space::read(class, &path, original, &blocks.fields(), &blocks.aliases);
        if space.places.is_empty() {
            return Err(format!(
                "{document} has no marked place; a search varies only marked values"
            ));
        }
        if space.size() == u64::MAX {
            return Err(format!(
                "the space of {document} has more points than {} can number; mark fewer places or fewer values",
                u64::MAX
            ));
        }
        Ok(Run {
            pack,
            state,
            class,
            document: path,
            original: original.clone(),
            digest: result::digest(&bytes),
            reference_digest,
            space,
            options: Options {
                reference,
                ..options.clone()
            },
            started: Instant::now(),
            runs: 0,
            scored: 0,
            deadline_hit: false,
            rng: Rng::new(options.seed),
            drew: false,
        })
    }

    /// What the search orders feasible candidates by: [`Order::Distance`] with a reference
    /// (D282), else [`Order::Kpis`].
    pub fn order(&self) -> Order {
        if self.options.reference.is_some() {
            Order::Distance
        } else {
            Order::Kpis
        }
    }

    /// The number of candidates of the space: its points less the baseline.
    pub fn candidates(&self) -> u64 {
        self.space.size().saturating_sub(1)
    }

    /// The points not scored.
    pub fn unscored(&self) -> u64 {
        self.candidates().saturating_sub(self.scored)
    }

    /// The deadline of the next tool run, the smaller of the run deadline and the time left,
    /// and whether it is the time left; none when no time is left.
    pub(crate) fn next_deadline(&self) -> Option<(Duration, bool)> {
        let limit = Duration::from_secs(self.options.time_limit_seconds);
        let left = limit.saturating_sub(self.started.elapsed());
        if left.is_zero() {
            return None;
        }
        let own = Duration::from_secs(self.options.deadline_seconds);
        Some(if left <= own {
            (left, true)
        } else {
            (own, false)
        })
    }

    /// One `check` run of the document `doc`, the file `file` (the original, or a written
    /// candidate), scored as the document of the search; with `simulate`, then one `simulate`
    /// run when the check answered, joined to it ([`simulate::join`]) under the deadline left. A
    /// run killed at the time left sets `deadline_hit` and says so in a fixed message, without
    /// the fraction of time it had.
    fn check(&mut self, file: &str, doc: &Value, deadline: Duration, limited: bool) -> Score {
        let checked = self.check_only(file, doc, deadline, limited);
        if !self.options.simulate || checked.state != CheckState::Ran {
            return checked;
        }
        self.simulate_after(file, checked)
    }

    /// The document `doc` as metaspec draws it, for the subjects of the check's findings.
    fn graph_of(&self, doc: &Value) -> graph::Graph {
        let blocks = self.pack.manifest.blocks();
        graph::read_with_aliases(
            self.class,
            &self.document,
            doc,
            &blocks.fields(),
            &blocks.aliases,
        )
    }

    /// Sets `deadline_hit` and the fixed message of `verb` when a run killed at the time left
    /// was cut by the time limit.
    fn cut(&mut self, limited: bool, state: CheckState, message: &mut Option<String>, verb: &str) {
        if limited && state == CheckState::TimedOut {
            self.deadline_hit = true;
            *message = Some(format!(
                "the {verb} was killed at the time limit of {} s",
                self.options.time_limit_seconds
            ));
        }
    }

    /// One `check` run of `file`, scored as the document of the search, without a simulation.
    pub(crate) fn check_only(
        &mut self,
        file: &str,
        doc: &Value,
        deadline: Duration,
        limited: bool,
    ) -> Score {
        let graph = self.graph_of(doc);
        let mut check = tool::check_as(
            self.pack,
            Some(&self.class.class),
            file,
            Some(&graph),
            Some(self.state),
            deadline,
        );
        self.runs += 1;
        self.cut(limited, check.state, &mut check.message, "check");
        score::of_check(self.pack, &self.document, check)
    }

    /// One `check` run of a batch of files, each with its document, scored as the document of
    /// the search, in their order ([`tool::check_batch`]).
    pub(crate) fn check_batch(
        &mut self,
        files: &[(&str, &Value)],
        deadline: Duration,
        limited: bool,
    ) -> Vec<Score> {
        let graphs: Vec<graph::Graph> = files.iter().map(|(_, doc)| self.graph_of(doc)).collect();
        let documents: Vec<(&str, Option<&graph::Graph>)> = files
            .iter()
            .zip(&graphs)
            .map(|((file, _), graph)| (*file, Some(graph)))
            .collect();
        let checks = tool::check_batch(self.pack, &documents, Some(self.state), deadline);
        self.runs += 1;
        checks
            .into_iter()
            .map(|mut check| {
                self.cut(limited, check.state, &mut check.message, "check");
                score::of_check(self.pack, &self.document, check)
            })
            .collect()
    }

    /// The simulation of a document whose check answered when the time limit has no time left.
    fn too_late(&mut self) -> Simulation {
        self.deadline_hit = true;
        Simulation {
            state: CheckState::TimedOut,
            message: Some(format!(
                "the time limit of {} s passed before the simulation ran",
                self.options.time_limit_seconds
            )),
            values: None,
            answer: None,
        }
    }

    /// One `simulate` run of `file`, whose check answered `checked`, under the deadline left,
    /// joined to the check ([`simulate::join`]), then with a reference its compare
    /// ([`Run::compare_after`]).
    pub(crate) fn simulate_after(&mut self, file: &str, checked: Score) -> Score {
        let Some((deadline, limited)) = self.next_deadline() else {
            let simulation = self.too_late();
            return simulate::join(self.pack, checked, simulation);
        };
        let mut simulation = tool::simulate(self.pack, file, Some(self.state), deadline);
        self.runs += 1;
        self.cut(
            limited,
            simulation.state,
            &mut simulation.message,
            "simulation",
        );
        let answer = simulation.answer.take();
        let joined = simulate::join(self.pack, checked, simulation);
        self.compare_after(file, joined, answer)
    }

    /// One `simulate` run of a batch of files whose checks answered, each with its check's
    /// score, under the deadline left, each joined to its check, in their order
    /// ([`tool::simulate_batch`]), then with a reference each compared ([`Run::compare_after`]).
    pub(crate) fn simulate_batch(&mut self, files: Vec<(&str, Score)>) -> Vec<Score> {
        let Some((deadline, limited)) = self.next_deadline() else {
            return files
                .into_iter()
                .map(|(_, checked)| {
                    let simulation = self.too_late();
                    simulate::join(self.pack, checked, simulation)
                })
                .collect();
        };
        let paths: Vec<&str> = files.iter().map(|(file, _)| *file).collect();
        let simulations = tool::simulate_batch(self.pack, &paths, Some(self.state), deadline);
        self.runs += 1;
        files
            .into_iter()
            .zip(simulations)
            .map(|((file, checked), mut simulation)| {
                self.cut(
                    limited,
                    simulation.state,
                    &mut simulation.message,
                    "simulation",
                );
                let answer = simulation.answer.take();
                let joined = simulate::join(self.pack, checked, simulation);
                self.compare_after(file, joined, answer)
            })
            .collect()
    }

    /// With a reference, one `compare` run of the simulation of `file` whose answer is `answer`
    /// under the deadline left, joined to its score ([`simulate::with_distance`]); the answer is
    /// written into the candidate's directory, or for the original document into a scratch
    /// directory of the state directory. Without a reference, or when the score did not run, the
    /// score as it is. When the time limit leaves no time, the score is `timed_out`.
    fn compare_after(&mut self, file: &str, joined: Score, answer: Option<Vec<u8>>) -> Score {
        let Some(reference) = self.options.reference.clone() else {
            return joined;
        };
        let Some(answer) = answer.filter(|_| joined.state == CheckState::Ran) else {
            return joined;
        };
        let comparison = match self.next_deadline() {
            None => {
                self.deadline_hit = true;
                tool::Comparison {
                    state: CheckState::TimedOut,
                    message: Some(format!(
                        "the time limit of {} s passed before the compare ran",
                        self.options.time_limit_seconds
                    )),
                    distances: None,
                }
            }
            Some((deadline, limited)) => {
                let own = Path::new(file)
                    .is_absolute()
                    .then(|| Path::new(file).parent())
                    .flatten();
                let scratch = match own {
                    Some(_) => None,
                    None => simulate::Scratch::new(self.state).ok(),
                };
                let dir = own.or(scratch.as_ref().map(simulate::Scratch::path));
                let mut comparison = match dir {
                    Some(dir) => tool::compare(
                        self.pack,
                        &reference,
                        &answer,
                        dir,
                        Some(self.state),
                        deadline,
                    ),
                    None => tool::Comparison {
                        state: CheckState::Failed,
                        message: Some(format!(
                            "a scratch directory cannot be made in {}",
                            self.state.display()
                        )),
                        distances: None,
                    },
                };
                self.runs += 1;
                self.cut(
                    limited,
                    comparison.state,
                    &mut comparison.message,
                    "compare",
                );
                comparison
            }
        };
        simulate::with_distance(joined, comparison)
    }

    /// The score of the original document, the first run of a search.
    pub fn baseline(&mut self) -> Score {
        let (deadline, limited) = self.next_deadline().unwrap_or((Duration::ZERO, true));
        let (file, doc) = (self.document.clone(), self.original.clone());
        self.check(&file, &doc, deadline, limited)
    }

    /// The result of the run: `baseline` and each scored candidate as a variant, `v1` up in the
    /// order scored, with its verdicts against the baseline and beside them its gate test
    /// ([`score::gate`]): `gate_failed` and `feasible`; then, once over all of them, the `front`
    /// and `best` of the order ([`order::rank_by`] in [`Run::order`]); with a reference the result
    /// records `order` and the reference's path and digest (D308).
    pub fn result(&self, baseline: Score, scored: Vec<Scored>, reason: StopReason) -> SearchResult {
        let variants: Vec<Variant> = scored
            .into_iter()
            .enumerate()
            .map(|(n, s)| {
                let mut v = Variant::new(&format!("v{}", n + 1), s.edits, &baseline, s.score);
                score::gate(&baseline, &mut v.score);
                v
            })
            .collect();
        let trace = variants
            .iter()
            .enumerate()
            .map(|(n, v)| Step {
                eval: n as u64 + 1,
                variant: v.id.clone(),
            })
            .collect();
        let ranking = order::rank_by(self.order(), &baseline, &variants);
        SearchResult {
            format: result::FORMAT.to_string(),
            pack: self.pack.manifest.pack.clone(),
            document: self.document.clone(),
            digest: self.digest.clone(),
            verb: Verb::Search,
            baseline: Baseline { score: baseline },
            seed: self.drew.then_some(self.options.seed),
            budget: self.options.budget,
            deadline_seconds: self.options.deadline_seconds,
            time_limit_seconds: Some(self.options.time_limit_seconds),
            strategy: None,
            beam_width: None,
            order: (self.order() == Order::Distance).then_some(Order::Distance),
            reference: self
                .options
                .reference
                .clone()
                .zip(self.reference_digest.clone())
                .map(|(path, digest)| result::Reference { path, digest }),
            runs: self.runs,
            stop: Stop {
                reason: reason.word(),
                evaluated: variants.len() as u64,
            },
            variants,
            trace,
            best: ranking.best,
            front: Some(ranking.front),
        }
    }
}

/// Scores `points` in the given order, one `check` run each (and one `simulate` run with
/// [`Options::simulate`]) on the candidate written into the scratch directory of the state
/// directory, under the budget and the time limit: it stops when
/// the budget is used or the time limit passed, so when less budget remains than there are
/// points, the first points up to the budget are scored. A point past the last of the space is
/// passed over. A candidate whose run timed out, was refused or failed is scored in that state.
///
/// When the manifest declares a `batch` for a verb the search runs, the points are scored in
/// groups instead ([`batch::score_points`]): one batch run per verb scores up to its `limit`
/// candidates.
pub fn score_points(run: &mut Run, points: &[u64]) -> Vec<Scored> {
    let size = batch::group_size(run);
    if size > 1 {
        return batch::score_points(run, points, size);
    }
    let mut out = Vec::new();
    for &point in points {
        if run.deadline_hit || run.scored >= run.options.budget {
            break;
        }
        let Some(candidate) = run.space.candidate(point) else {
            continue;
        };
        let Some((deadline, limited)) = run.next_deadline() else {
            run.deadline_hit = true;
            break;
        };
        let score = match candidate.write_beside(run.state, &run.document, Some(&run.pack.root)) {
            Ok(written) => {
                let file = written.path().to_string_lossy().into_owned();
                run.check(&file, &candidate.document, deadline, limited)
            }
            Err(e) => score::of_check(
                run.pack,
                &run.document,
                tool::Check {
                    state: CheckState::Failed,
                    message: Some(format!("the candidate cannot be written: {e}")),
                    result: None,
                },
            ),
        };
        run.scored += 1;
        out.push(Scored {
            point,
            edits: candidate.edits,
            score,
        });
    }
    out
}

/// Bounded enumeration of `document` (a path inside the pack), refused as [`Run::start`]
/// refuses: the baseline, then one point per step, or with a declared `batch` the points of one
/// group per step, never more than the budget left. When the candidates fit the budget, the
/// points from 1 up in odometer order and no draw; when there are more of them than the budget,
/// the points of a [`Sample`] of the run's stream, one draw per point. After each step
/// [`stop_reason`] decides whether the search goes on. Every scored candidate is a variant; the
/// enumeration picks none, and the result has the `front` and `best` of [`Run::result`].
pub fn enumerate(
    pack: &Pack,
    document: &str,
    state: Option<&Path>,
    options: &Options,
) -> Result<SearchResult, String> {
    let mut run = Run::start(pack, document, state, options)?;
    let candidates = run.candidates();
    let mut sample = (candidates > options.budget).then(|| Sample::new(candidates));
    run.drew = sample.is_some();
    let baseline = run.baseline();
    let mut scored = Vec::new();
    let mut odometer = 1..=candidates;
    let step = batch::group_size(&run) as u64;
    let reason = loop {
        let at = |n: u64| usize::try_from(n).unwrap_or(usize::MAX);
        let unscored = run.unscored();
        if let Some(reason) = stop_reason(
            run.deadline_hit,
            at(run.scored),
            at(options.budget),
            true,
            at(unscored),
        ) {
            break reason;
        }
        let step = step
            .min(options.budget.saturating_sub(run.scored))
            .min(unscored);
        let points: Vec<u64> = (0..step)
            .map(|_| {
                match &mut sample {
                    Some(s) => s.next(&mut run.rng),
                    None => odometer.next(),
                }
                .expect("a point is left while points are unscored")
            })
            .collect();
        scored.extend(score_points(&mut run, &points));
    };
    Ok(run.result(baseline, scored, reason))
}
