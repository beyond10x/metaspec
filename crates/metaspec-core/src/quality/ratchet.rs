//! The ratchet: each value of a report held against a baseline per pack and measure, format
//! `metaspec-quality-baseline/1` (`schema/metaspec-quality-baseline-1.schema.json`), one file
//! `<pack>/<measure>.json`. The first value of a measure sets its baseline, with the direction
//! of the measure's row in metaspec's catalogue; a better value is written into it; an equal
//! one is taken and the file left as it is (its source digest too); a worse one fails (exit 1),
//! naming the measure, the value and the baseline, and the file stays as it is. Two integers
//! are compared exactly, any other pair as `f64`. A gap reading has no value: the baseline is
//! kept and the gap printed.
//!
//! Where the files are ([`Place`]): one directory given (`--baselines`), or by the report's
//! visibility ([`home`]): the checkout of metaspec, `quality/baselines/`, for a public report
//! and for a report of a fixture pack measured with the manifest metaspec carries; the user's
//! state directory, `quality/baselines/` in it, for every other report, never the checkout.

use super::catalogue::Catalogue;
use super::registry;
use super::report::{self, QualityReport, Reading};
use crate::manifest::Visibility;
use crate::pack;
use crate::tool;
use serde::{Deserialize, Serialize};
use serde_json::{Number, Value};
use std::cmp::Ordering;
use std::collections::BTreeMap;
use std::path::{Component, Path, PathBuf};

/// The format of a baseline.
pub const FORMAT: &str = "metaspec-quality-baseline/1";

/// The schema of the format.
pub const SCHEMA: &str = include_str!("../../../../schema/metaspec-quality-baseline-1.schema.json");

/// The file of the schema in a checkout; with `kpis/catalogue.yaml` it marks a checkout of
/// metaspec ([`checkout`]).
const SCHEMA_FILE: &str = "schema/metaspec-quality-baseline-1.schema.json";

/// The baselines under a checkout or a state directory.
const BASELINES: &str = "quality/baselines";

/// The baseline of one measure for one pack.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Baseline {
    pub format: String,
    pub pack: String,
    pub measure: String,
    pub value: Number,
    /// The direction the value was taken with: the direction of the measure's row.
    pub direction: String,
    /// The source digest of the report the value was taken from.
    pub source_digest: String,
}

/// Where the baselines are kept.
#[derive(Debug, Clone)]
pub enum Place {
    /// One directory for every pack, `<dir>/<pack>/<measure>.json` (`--baselines`).
    Dir(PathBuf),
    /// By the report ([`home`]): `<checkout>/quality/baselines/<pack>/` for a public report and
    /// a report of a fixture pack, `<state>/quality/baselines/<pack>/` for every other one.
    ByPack {
        checkout: Option<PathBuf>,
        state: Option<PathBuf>,
    },
}

/// Where the baselines of a report kept by the pack belong.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Home {
    /// `quality/baselines/` of the metaspec checkout, committed.
    Checkout,
    /// `quality/baselines/` of the user's state directory.
    State,
}

/// The source digests of the fixture packs one run has loaded, by pack name; `Err` with the
/// reason when the fixture pack could not be loaded.
pub type Fixtures = BTreeMap<String, Result<String, String>>;

impl Place {
    /// By the pack, with the user's state directory (`$XDG_STATE_HOME/metaspec`, else
    /// `~/.local/state/metaspec`, the one that holds `trust.json`).
    pub fn by_pack(checkout: Option<PathBuf>) -> Place {
        Place::ByPack {
            checkout,
            state: tool::state_dir(),
        }
    }

    /// The directory of a report's baselines, or why there is none (exit 2).
    fn dir(
        &self,
        report: &QualityReport,
        compile: &dyn Fn(&Path) -> Result<Value, String>,
        fixtures: &mut Fixtures,
    ) -> Result<PathBuf, String> {
        let pack = &report.pack;
        match self {
            Place::Dir(dir) => Ok(dir.join(pack)),
            Place::ByPack { checkout, state } => {
                match home(report, checkout.as_deref(), compile, fixtures) {
                    Home::State => state
                        .as_ref()
                        .map(|s| s.join(BASELINES).join(pack))
                        .ok_or_else(|| {
                            format!(
                                "the baselines of the private pack {pack} are kept in the state directory, and neither XDG_STATE_HOME nor HOME is set; give --baselines"
                            )
                        }),
                    Home::Checkout => checkout
                        .as_ref()
                        .map(|c| c.join(BASELINES).join(pack))
                        .ok_or_else(|| {
                            format!(
                                "the baselines of the public pack {pack} are kept in a checkout of metaspec, and the current directory is in none; run there or give --baselines"
                            )
                        }),
                }
            }
        }
    }
}

/// Where a report's baselines belong, by the visibility of the manifest it was measured with
/// (D390), never by the pack's name alone:
///
/// - a `public` report: the checkout;
/// - a report of a fixture pack: the checkout, when the checkout carries the fixture
///   (`fixtures/manifests/<pack>.yaml` and `fixtures/packs/<pack>/`) and the report's pack and
///   source digest are those of that fixture loaded with that manifest; a manifest that keeps a
///   fixture's name and measures other sources, or the same sources with another manifest, has
///   another digest;
/// - every other report, `private` or without `visibility` (written before the field): the
///   state directory.
pub fn home(
    report: &QualityReport,
    checkout: Option<&Path>,
    compile: &dyn Fn(&Path) -> Result<Value, String>,
    fixtures: &mut Fixtures,
) -> Home {
    if report.visibility == Some(Visibility::Public) {
        return Home::Checkout;
    }
    let Some(checkout) = checkout else {
        return Home::State;
    };
    match fixture_digest(checkout, &report.pack, compile, fixtures) {
        Some(Ok(digest)) if *digest == report.source_digest => Home::Checkout,
        _ => Home::State,
    }
}

/// The source digest of the fixture pack `pack` of a checkout, loaded with its manifest
/// (`fixtures/manifests/<pack>.yaml`, `fixtures/packs/<pack>/`), once per run; `None` when the
/// checkout carries no fixture of that name.
fn fixture_digest<'a>(
    checkout: &Path,
    pack: &str,
    compile: &dyn Fn(&Path) -> Result<Value, String>,
    fixtures: &'a mut Fixtures,
) -> Option<&'a Result<String, String>> {
    let manifest = checkout
        .join("fixtures/manifests")
        .join(format!("{pack}.yaml"));
    let dir = checkout.join("fixtures/packs").join(pack);
    if !one_component(pack) || !manifest.is_file() || !dir.is_dir() {
        return None;
    }
    Some(fixtures.entry(pack.to_string()).or_insert_with(|| {
        let (report, loaded) = pack::load(&dir, &manifest, compile);
        match loaded {
            Some(loaded) if loaded.manifest.pack == pack => Ok(registry::source_digest(&loaded)),
            Some(loaded) => Err(format!(
                "the fixture manifest names the pack {}",
                loaded.manifest.pack
            )),
            None => Err(report
                .errors
                .iter()
                .map(|e| e.message.clone())
                .collect::<Vec<_>>()
                .join("; ")),
        }
    }))
}

/// The checkout of metaspec that holds `from`: the nearest directory, `from` or above it, with
/// `kpis/catalogue.yaml` and the schema of the baselines.
pub fn checkout(from: &Path) -> Option<PathBuf> {
    from.ancestors()
        .find(|d| d.join("kpis/catalogue.yaml").is_file() && d.join(SCHEMA_FILE).is_file())
        .map(Path::to_path_buf)
}

/// What a run printed and its exit code: 0 when every value was taken (gaps included), 1 when a
/// value is worse than its baseline or a report or baseline is refused, 2 when the place of a
/// pack's baselines is not known.
#[derive(Debug, Clone, Default)]
pub struct Held {
    pub out: String,
    pub err: String,
    pub code: u8,
}

impl Held {
    fn fail(&mut self, code: u8, line: String) {
        self.err.push_str(&format!("metaspec: {line}\n"));
        self.code = self.code.max(code);
    }
}

/// Holds every value of the reports against its baseline, the reports in the order given. Every
/// report is read and checked against its schema first; when one is refused nothing is written.
/// A fixture pack is loaded with `ess specify compile` ([`crate::ess_compile`]) to tell its
/// reports from those of a manifest that keeps its name ([`home`]).
pub fn ratchet(reports: &[PathBuf], place: &Place, catalogue: &Catalogue) -> Held {
    ratchet_with(reports, place, catalogue, &pack::ess_compile)
}

/// [`ratchet`] with the compiler a fixture pack is loaded with.
pub fn ratchet_with(
    reports: &[PathBuf],
    place: &Place,
    catalogue: &Catalogue,
    compile: &dyn Fn(&Path) -> Result<Value, String>,
) -> Held {
    let mut held = Held::default();
    let mut read = Vec::new();
    for path in reports {
        match read_report(path) {
            Ok(report) => read.push((path, report)),
            Err(why) => held.fail(1, format!("{}: {why}", path.display())),
        }
    }
    if held.code != 0 {
        return held;
    }
    let (mut set, mut taken, mut worse, mut gaps) = (0, 0, 0, 0);
    let mut fixtures = Fixtures::new();
    for (path, report) in read {
        if !one_component(&report.pack) {
            held.fail(
                1,
                format!(
                    "{}: the pack {:?} is no file name",
                    path.display(),
                    report.pack
                ),
            );
            continue;
        }
        let dir = match place.dir(&report, compile, &mut fixtures) {
            Ok(dir) => dir,
            Err(why) => {
                held.fail(2, why);
                continue;
            }
        };
        if let Some(Err(why)) = fixtures.get(&report.pack) {
            held.out.push_str(&format!(
                "{}: the fixture pack of the checkout does not load ({why}); the report is held as a private pack's\n",
                report.pack
            ));
        }
        for m in &report.measurements {
            let subject = format!("{} {}", report.pack, m.measure);
            let value = match &m.reading {
                Reading::Gap { gap } => {
                    gaps += 1;
                    held.out
                        .push_str(&format!("{subject}: gap: {gap}; the baseline is kept\n"));
                    continue;
                }
                Reading::Value { value } => value,
            };
            let Some(row) = catalogue.get(&m.measure) else {
                held.fail(1, format!("{subject}: no row of metaspec's catalogue"));
                continue;
            };
            if !one_component(&m.measure) {
                held.fail(1, format!("{subject}: the measure is no file name"));
                continue;
            }
            let direction = row.direction.as_str();
            let file = dir.join(format!("{}.json", m.measure));
            let next = Baseline {
                format: FORMAT.to_string(),
                pack: report.pack.clone(),
                measure: m.measure.clone(),
                value: value.clone(),
                direction: direction.to_string(),
                source_digest: report.source_digest.clone(),
            };
            let old = match read_baseline(&file, &next) {
                Ok(old) => old,
                Err(why) => {
                    held.fail(1, format!("{subject}: {}: {why}", file.display()));
                    continue;
                }
            };
            let Some(old) = old else {
                match write(&file, &next) {
                    Ok(()) => {
                        set += 1;
                        held.out
                            .push_str(&format!("{subject}: baseline set: {value} ({direction})\n"));
                    }
                    Err(why) => held.fail(1, format!("{subject}: {}: {why}", file.display())),
                }
                continue;
            };
            if old.direction != direction {
                held.fail(
                    1,
                    format!(
                        "{subject}: the baseline {} was taken {}, and the row of metaspec's catalogue is {direction}; the baseline is kept",
                        old.value, old.direction
                    ),
                );
                continue;
            }
            let order = compare(value, &old.value);
            let better = match row.direction {
                super::catalogue::Direction::HigherIsBetter => order == Some(Ordering::Greater),
                super::catalogue::Direction::LowerIsBetter => order == Some(Ordering::Less),
            };
            if order == Some(Ordering::Equal) {
                taken += 1;
                held.out.push_str(&format!(
                    "{subject}: {value} taken, equal to the baseline {}; the file is kept\n",
                    old.value
                ));
                continue;
            }
            if !better {
                worse += 1;
                held.fail(
                    1,
                    format!(
                        "{subject}: {value} is worse than the baseline {} ({direction}); the baseline is kept",
                        old.value
                    ),
                );
                continue;
            }
            match write(&file, &next) {
                Ok(()) => {
                    taken += 1;
                    held.out.push_str(&format!(
                        "{subject}: {value} taken, better than the baseline {}\n",
                        old.value
                    ));
                }
                Err(why) => held.fail(1, format!("{subject}: {}: {why}", file.display())),
            }
        }
    }
    held.out.push_str(&format!(
        "ratchet: {set} set, {taken} taken, {worse} worse, {gaps} gap(s)\n"
    ));
    held
}

/// Whether a name is one normal component of a path, so a file of it stays in its directory.
fn one_component(name: &str) -> bool {
    let mut parts = Path::new(name).components();
    matches!(parts.next(), Some(Component::Normal(_))) && parts.next().is_none()
}

/// How `now` compares with `then` (D393): two JSON integers exactly, as `i128`, so a value one
/// apart above 2^53 is not equal; any other pair as `f64` (`1.0` equals `1`). `None` when the
/// two do not compare, which the ratchet takes for worse.
fn compare(now: &Number, then: &Number) -> Option<Ordering> {
    match (integer(now), integer(then)) {
        (Some(a), Some(b)) => Some(a.cmp(&b)),
        _ => now.as_f64()?.partial_cmp(&then.as_f64()?),
    }
}

fn integer(n: &Number) -> Option<i128> {
    n.as_i64()
        .map(i128::from)
        .or_else(|| n.as_u64().map(i128::from))
}

fn read_report(path: &Path) -> Result<QualityReport, String> {
    let text = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
    let value: Value = serde_json::from_str(&text).map_err(|e| format!("no JSON report: {e}"))?;
    if let Err(issues) = report::validate(&value) {
        let lines: Vec<String> = issues.into_iter().map(|i| i.message).collect();
        return Err(format!(
            "no report of format {}: {}",
            report::FORMAT,
            lines.join("; ")
        ));
    }
    serde_json::from_value(value).map_err(|e| format!("no report: {e}"))
}

/// The baseline in `file`, `None` when there is none yet. A file that does not follow the
/// schema, or is of another pack or measure than `next`, is refused.
fn read_baseline(file: &Path, next: &Baseline) -> Result<Option<Baseline>, String> {
    let text = match std::fs::read_to_string(file) {
        Ok(text) => text,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(e.to_string()),
    };
    let value: Value = serde_json::from_str(&text).map_err(|e| format!("no JSON: {e}"))?;
    let schema: Value = serde_json::from_str(SCHEMA).expect("the baseline schema is JSON");
    let validator = jsonschema::validator_for(&schema).expect("the baseline schema compiles");
    let errors: Vec<String> = validator
        .iter_errors(&value)
        .map(|e| format!("at {}: {e}", e.instance_path()))
        .collect();
    if !errors.is_empty() {
        return Err(format!(
            "no baseline of format {FORMAT}: {}",
            errors.join("; ")
        ));
    }
    let old: Baseline = serde_json::from_value(value).map_err(|e| e.to_string())?;
    if old.pack != next.pack || old.measure != next.measure {
        return Err(format!(
            "the baseline of {} {}, not of {} {}",
            old.pack, old.measure, next.pack, next.measure
        ));
    }
    Ok(Some(old))
}

/// Writes a baseline, through a file beside it renamed over it; a file that holds the same
/// bytes already is left as it is.
fn write(file: &Path, baseline: &Baseline) -> Result<(), String> {
    let text = serde_json::to_string_pretty(baseline).map_err(|e| e.to_string())? + "\n";
    if std::fs::read_to_string(file).is_ok_and(|old| old == text) {
        return Ok(());
    }
    let dir = file.parent().ok_or("no directory")?;
    std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    let partial = file.with_extension(format!("json.{}.tmp", std::process::id()));
    std::fs::write(&partial, text).map_err(|e| e.to_string())?;
    std::fs::rename(&partial, file).map_err(|e| e.to_string())
}
