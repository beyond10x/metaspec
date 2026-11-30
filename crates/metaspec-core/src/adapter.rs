//! The adapter of a verb: what the manifest declares about a pack's tool, applied to one run.
//!
//! A pack's tool answers in the pack's own format. The manifest says where in that answer the
//! result of a document is, how it says valid, which lists hold findings and how one entry maps
//! to a finding (`crate::manifest::CheckAdapter`); for a simulation, where its KPI values are
//! (`crate::manifest::SimulateAdapter`). This module applies that mapping; it knows no pack.

use crate::graph::Graph;
use crate::manifest::{
    Batch, CheckAdapter, CompareAdapter, CompareGroup, FindingList, Gate, KpiMap, NOT_RUN_MESSAGE,
    NotRun, SimulateAdapter, SubjectKind, SubjectMap, SubjectRule, Test, Unknown,
};
use crate::tool::{FINDINGS_FORMAT, Finding, Findings, findings as validate_findings};
use serde::{Deserialize, Serialize};
use serde_json::{Number, Value};
use std::collections::BTreeMap;

/// What one run of the tool came to, before the adapter reads it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Exit {
    /// The exit code; none when a signal ended the run.
    pub code: Option<i32>,
    pub stdout: Vec<u8>,
    /// The first line of stderr, for a message.
    pub stderr: String,
}

/// What the adapter read from a run.
#[derive(Debug, Clone, PartialEq)]
pub enum Mapped {
    /// The result of the document, in `metaspec-findings/1`.
    Findings(Findings),
    /// The tool refused the document with this text (the adapter's `error`).
    Refused(String),
    /// The answer is not what the adapter declares.
    Failed(String),
}

/// Reads a run of the tool's check with the manifest's adapter. `graph` is the document as
/// metaspec drew it; a subject rule with `unknown: document` looks its ids up in it. After the
/// tool's findings come metaspec's own, which never gate: one `unread_key` per key of
/// [`Graph::unread`] and one `unread_member` per member of [`unread_members`].
pub fn check(adapter: &CheckAdapter, exit: &Exit, graph: Option<&Graph>) -> Mapped {
    let answer: Option<Value> = serde_json::from_slice(&exit.stdout).ok();
    let result = match result_of(
        answer.as_ref(),
        exit,
        &adapter.at,
        adapter.error.as_deref(),
        &adapter.exit_codes(),
        First::Error,
    ) {
        Ok(result) => result,
        Err(NoResult::Refused(text)) => return Mapped::Refused(text),
        Err(NoResult::Failed(why)) => return Mapped::Failed(why),
    };
    mapped(adapter, result, graph)
}

/// The findings of one result, validated as `metaspec-findings/1`.
fn mapped(adapter: &CheckAdapter, result: &Value, graph: Option<&Graph>) -> Mapped {
    match read(adapter, result, graph) {
        Ok(findings) => {
            match validate_findings(&serde_json::to_value(&findings).unwrap_or_default()) {
                Ok(findings) => Mapped::Findings(findings),
                Err(why) => Mapped::Failed(why),
            }
        }
        Err(why) => Mapped::Failed(why),
    }
}

/// Reads a batch run of the tool's check ([`Batch`]): one mapping per document, `graphs` the
/// documents as metaspec drew them, in the order of the run's paths. An entry with a text at the
/// adapter's `error` refuses its document; any other entry is read as [`check`] reads a result.
/// The whole run fails, with the reason, on an exit code outside the adapter's `exit`, no list
/// at the batch's `at`, or a list of another length than `graphs`.
pub fn check_batch(
    adapter: &CheckAdapter,
    batch: &Batch,
    exit: &Exit,
    graphs: &[Option<&Graph>],
) -> Result<Vec<Mapped>, String> {
    let answer: Option<Value> = serde_json::from_slice(&exit.stdout).ok();
    let list = entries(
        answer.as_ref(),
        exit,
        &batch.at,
        &adapter.exit_codes(),
        graphs.len(),
    )?;
    Ok(list
        .iter()
        .zip(graphs)
        .map(
            |(entry, graph)| match refusal(entry, adapter.error.as_deref()) {
                Some(text) => Mapped::Refused(text),
                None => mapped(adapter, entry, *graph),
            },
        )
        .collect())
}

/// Reads a batch run of the tool's simulation ([`Batch`]) of `n` documents: one reading per
/// document, in the order of the run's paths. An entry with a text at the adapter's `error`
/// refuses its document; any other entry is read as [`simulate`] reads a result. The whole run
/// fails as in [`check_batch`].
pub fn simulate_batch(
    adapter: &SimulateAdapter,
    batch: &Batch,
    exit: &Exit,
    n: usize,
) -> Result<Vec<Simulated>, String> {
    let answer: Option<Value> = serde_json::from_slice(&exit.stdout).ok();
    let list = entries(answer.as_ref(), exit, &batch.at, &adapter.exit_codes(), n)?;
    Ok(list
        .iter()
        .map(|entry| match refusal(entry, adapter.error.as_deref()) {
            Some(text) => Simulated::Refused(text),
            None => simulated(adapter, entry),
        })
        .collect())
}

/// The text at `error` in one entry, which refuses its document.
fn refusal(entry: &Value, error: Option<&str>) -> Option<String> {
    error
        .and_then(|e| entry.pointer(e))
        .and_then(Value::as_str)
        .map(String::from)
}

/// The list of `n` entries of a batch run at `at`, or why the whole run failed: an exit code
/// outside `codes`, no JSON on stdout, no list at `at`, or a list of another length.
fn entries<'a>(
    answer: Option<&'a Value>,
    exit: &Exit,
    at: &str,
    codes: &[i32],
    n: usize,
) -> Result<&'a [Value], String> {
    let code = exit
        .code
        .map_or(String::from("a signal"), |c| format!("exit {c}"));
    if !exit.code.is_some_and(|c| codes.contains(&c)) {
        let tail = if exit.stderr.is_empty() {
            String::new()
        } else {
            format!(": {}", exit.stderr)
        };
        return Err(format!(
            "the batch ended with {code}, which the adapter names as no answer{tail}"
        ));
    }
    let Some(answer) = answer else {
        return Err(format!("the batch ended with {code} and no JSON on stdout"));
    };
    let Some(Value::Array(list)) = answer.pointer(at) else {
        return Err(format!("the batch ended with {code} and no list at {at:?}"));
    };
    if list.len() != n {
        return Err(format!(
            "the batch answered {} entries for {n} documents",
            list.len()
        ));
    }
    Ok(list)
}

/// Why a run has no result to read.
enum NoResult {
    Refused(String),
    Failed(String),
}

/// Which decides first about a run, the text at the adapter's `error` or the exit code.
#[derive(Clone, Copy, PartialEq, Eq)]
enum First {
    /// The check adapter: a text at `error` refuses the run whatever the exit code.
    Error,
    /// The simulate adapter: an exit code outside `codes` fails the run, and a text at `error`
    /// becomes its message; only with an exit in `codes` does that text refuse the run.
    Exit,
}

/// The document's result in a run's answer, as every adapter finds it. With [`First::Error`]
/// a text at `error` refuses the run whatever the exit code, then an exit code outside `codes`
/// is no answer; with [`First::Exit`] the exit code decides first (see [`First`]). No JSON on
/// stdout, or nothing at `at`, fails the run.
fn result_of<'a>(
    answer: Option<&'a Value>,
    exit: &Exit,
    at: &str,
    error: Option<&str>,
    codes: &[i32],
    first: First,
) -> Result<&'a Value, NoResult> {
    let result = answer.and_then(|a| a.pointer(at));
    let text = match (result, error) {
        (Some(result), Some(error)) => result.pointer(error).and_then(Value::as_str),
        _ => None,
    };
    if first == First::Error
        && let Some(text) = text
    {
        return Err(NoResult::Refused(text.to_string()));
    }
    let code = exit
        .code
        .map_or(String::from("a signal"), |c| format!("exit {c}"));
    if !exit.code.is_some_and(|c| codes.contains(&c)) {
        let tail = match text {
            Some(text) => format!(": {text}"),
            None if exit.stderr.is_empty() => String::new(),
            None => format!(": {}", exit.stderr),
        };
        return Err(NoResult::Failed(format!(
            "the tool ended with {code}, which the adapter names as no answer{tail}"
        )));
    }
    if let Some(text) = text {
        return Err(NoResult::Refused(text.to_string()));
    }
    result.ok_or_else(|| {
        let why = if answer.is_none() {
            String::from("no JSON on stdout")
        } else {
            format!("nothing at {at:?}")
        };
        NoResult::Failed(format!("the tool ended with {code} and {why}"))
    })
}

/// The KPI values a simulation answered for one document.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Values {
    /// The values by KPI id.
    pub kpis: BTreeMap<String, Number>,
    /// The values per part: by part name, then by KPI id.
    pub per_part: BTreeMap<String, BTreeMap<String, Number>>,
    /// The values per subject of an axis the adapter's `subjects` names: by axis, then by
    /// subject, then by KPI id. An axis the answer does not hold is not in it.
    pub figures: BTreeMap<String, BTreeMap<String, BTreeMap<String, Number>>>,
}

/// What the simulate adapter read from a run.
#[derive(Debug, Clone, PartialEq)]
pub enum Simulated {
    /// The KPI values of the document as simulated.
    Values(Values),
    /// The tool refused the document with this text (the adapter's `error`, or `valid` false).
    Refused(String),
    /// The answer is not what the adapter declares.
    Failed(String),
}

/// Reads a run of the tool's simulation with the manifest's adapter: the result is found as
/// [`check`] finds it, except that the exit code decides first: an exit outside the adapter's
/// `exit` fails the run, a text at `error` its message; with an exit in it, that text refuses
/// the run. `valid` false refuses the run; the mapping at `kpis` is required and the ones at
/// `per_part` and at each axis of `subjects` optional; an entry whose value is no number fails
/// the run.
pub fn simulate(adapter: &SimulateAdapter, exit: &Exit) -> Simulated {
    let answer: Option<Value> = serde_json::from_slice(&exit.stdout).ok();
    let result = match result_of(
        answer.as_ref(),
        exit,
        &adapter.at,
        adapter.error.as_deref(),
        &adapter.exit_codes(),
        First::Exit,
    ) {
        Ok(result) => result,
        Err(NoResult::Refused(text)) => return Simulated::Refused(text),
        Err(NoResult::Failed(why)) => return Simulated::Failed(why),
    };
    simulated(adapter, result)
}

/// The values of one result, refused when `valid` is false.
fn simulated(adapter: &SimulateAdapter, result: &Value) -> Simulated {
    match read_values(adapter, result) {
        Ok(Some(values)) => Simulated::Values(values),
        Ok(None) => Simulated::Refused(format!(
            "the simulation did not take the document: the test at {:?} is false",
            adapter.valid.as_ref().map_or("", |t| t.at.as_str())
        )),
        Err(why) => Simulated::Failed(why),
    }
}

/// The values of a result; none when `valid` says the simulation did not take the document.
fn read_values(adapter: &SimulateAdapter, result: &Value) -> Result<Option<Values>, String> {
    if let Some(test) = &adapter.valid
        && !truth(test, result)?
    {
        return Ok(None);
    }
    let kpis = match result.pointer(&adapter.kpis.at) {
        Some(map @ Value::Object(_)) => numbers(map, &adapter.kpis, String::new())?,
        _ => {
            return Err(format!(
                "the answer has no mapping of KPIs at {:?}",
                adapter.kpis.at
            ));
        }
    };
    let mut per_part = BTreeMap::new();
    if let Some(parts) = &adapter.per_part {
        match result.pointer(&parts.at) {
            None | Some(Value::Null) => {}
            Some(Value::Object(map)) => {
                for (part, values) in map {
                    let of = format!(" of the part {part}");
                    per_part.insert(part.clone(), numbers(values, parts, of)?);
                }
            }
            Some(_) => {
                return Err(format!(
                    "the answer has no mapping of parts at {:?}",
                    parts.at
                ));
            }
        }
    }
    let mut figures = BTreeMap::new();
    for (axis, subjects) in &adapter.subjects {
        match result.pointer(&subjects.at) {
            None | Some(Value::Null) => {}
            Some(Value::Object(map)) => {
                let mut of_axis = BTreeMap::new();
                for (subject, values) in map {
                    let of = format!(" of the {axis} {subject}");
                    of_axis.insert(subject.clone(), numbers(values, subjects, of)?);
                }
                figures.insert(axis.clone(), of_axis);
            }
            Some(_) => {
                return Err(format!(
                    "the answer has no mapping of the axis {axis} at {:?}",
                    subjects.at
                ));
            }
        }
    }
    Ok(Some(Values {
        kpis,
        per_part,
        figures,
    }))
}

/// One figure of a compare's answer: its group (a word of the adapter's `groups`), its subject
/// (none in a group read without subjects), its KPI id and the tool's verdict. A comparable
/// figure has the measured and the simulated number, their difference as the tool answered it
/// and the distance, the absolute value of that difference, lower is better; one that is not
/// comparable has none of these four, and the tool's reason when it gives one.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Distance {
    pub group: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub subject: Option<String>,
    pub id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub measured: Option<Number>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub simulated: Option<Number>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub difference: Option<Number>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub distance: Option<Number>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unit: Option<String>,
    pub verdict: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
}

impl Distance {
    /// Whether the tool compared the figure: it answered a difference.
    pub fn comparable(&self) -> bool {
        self.difference.is_some()
    }
}

/// What the compare adapter read from a run.
#[derive(Debug, Clone, PartialEq)]
pub enum Compared {
    /// The figures of the answer, in the order of group, subject and KPI id.
    Distances(Vec<Distance>),
    /// The answer is not what the adapter declares, or the run ended with an exit outside it.
    Failed(String),
}

/// Reads a run of the tool's compare with the manifest's adapter: an exit outside the adapter's
/// `exit`, or no JSON on stdout, fails the run; then each group of the adapter, read at its `at`
/// (left out, or null: none of it), gives one [`Distance`] per entry. An entry with a number at
/// `difference` needs numbers at `measured` and `simulated`; any other value there, an entry that
/// is no mapping, or no text at `verdict` in a group that names no verdict word of its own fails
/// the run.
pub fn compare(adapter: &CompareAdapter, exit: &Exit) -> Compared {
    let code = exit
        .code
        .map_or(String::from("a signal"), |c| format!("exit {c}"));
    if !exit.code.is_some_and(|c| adapter.exit_codes().contains(&c)) {
        let tail = if exit.stderr.is_empty() {
            String::new()
        } else {
            format!(": {}", exit.stderr)
        };
        return Compared::Failed(format!(
            "the compare ended with {code}, which the adapter names as no answer{tail}"
        ));
    }
    let Ok(answer) = serde_json::from_slice::<Value>(&exit.stdout) else {
        return Compared::Failed(format!(
            "the compare ended with {code} and no JSON on stdout"
        ));
    };
    match read_distances(adapter, &answer) {
        Ok(distances) => Compared::Distances(distances),
        Err(why) => Compared::Failed(why),
    }
}

fn read_distances(adapter: &CompareAdapter, answer: &Value) -> Result<Vec<Distance>, String> {
    let mut out = Vec::new();
    for (group, spec) in &adapter.groups {
        let map = match answer.pointer(&spec.at) {
            None | Some(Value::Null) => continue,
            Some(Value::Object(map)) => map,
            Some(_) => {
                return Err(format!(
                    "the answer has no mapping of the group {group} at {:?}",
                    spec.at
                ));
            }
        };
        if spec.per_subject {
            for (subject, ids) in map {
                let Value::Object(ids) = ids else {
                    return Err(format!(
                        "the figures of the subject {subject} of the group {group} are no mapping"
                    ));
                };
                for (id, entry) in ids {
                    out.push(distance(adapter, (group, spec), Some(subject), id, entry)?);
                }
            }
        } else {
            for (id, entry) in map {
                out.push(distance(adapter, (group, spec), None, id, entry)?);
            }
        }
    }
    out.sort_by(|a, b| (&a.group, &a.subject, &a.id).cmp(&(&b.group, &b.subject, &b.id)));
    Ok(out)
}

/// One entry of a compare's answer as a [`Distance`].
fn distance(
    adapter: &CompareAdapter,
    (group, spec): (&str, &CompareGroup),
    subject: Option<&String>,
    id: &str,
    entry: &Value,
) -> Result<Distance, String> {
    let of = match subject {
        Some(s) => format!("the figure {id} of {s} in the group {group}"),
        None => format!("the figure {id} in the group {group}"),
    };
    if !entry.is_object() {
        return Err(format!("{of} is no mapping"));
    }
    let text = |at: &Option<String>| -> Option<String> {
        at.as_deref()
            .and_then(|p| entry.pointer(p))
            .and_then(Value::as_str)
            .map(String::from)
    };
    let number = |at: &str| -> Result<Option<Number>, String> {
        match entry.pointer(at) {
            None | Some(Value::Null) => Ok(None),
            Some(Value::Number(n)) => Ok(Some(n.clone())),
            Some(_) => Err(format!("{of} has no number at {at:?}")),
        }
    };
    let Some(verdict) = text(&Some(adapter.verdict.clone())).or_else(|| spec.verdict.clone())
    else {
        return Err(format!("{of} has no verdict at {:?}", adapter.verdict));
    };
    let difference = number(&adapter.difference)?;
    let (measured, simulated) = (number(&adapter.measured)?, number(&adapter.simulated)?);
    let distance = match &difference {
        None => None,
        Some(d) => {
            if measured.is_none() || simulated.is_none() {
                return Err(format!(
                    "{of} has a difference and no number at {:?} or {:?}",
                    adapter.measured, adapter.simulated
                ));
            }
            Some(absolute(d))
        }
    };
    let comparable = difference.is_some();
    Ok(Distance {
        group: group.to_string(),
        subject: subject.cloned(),
        id: id.to_string(),
        measured: measured.filter(|_| comparable),
        simulated: simulated.filter(|_| comparable),
        difference,
        distance,
        unit: text(&adapter.unit),
        verdict,
        reason: if comparable {
            None
        } else {
            text(&adapter.reason)
        },
    })
}

/// The absolute value of a number, an integer kept an integer.
fn absolute(n: &Number) -> Number {
    if let Some(i) = n.as_i64() {
        return match i.checked_abs() {
            Some(a) => Number::from(a),
            None => Number::from(i.unsigned_abs()),
        };
    }
    if n.is_u64() {
        return n.clone();
    }
    n.as_f64()
        .and_then(|f| Number::from_f64(f.abs()))
        .unwrap_or_else(|| n.clone())
}

/// The numbers of a mapping from a KPI id to a value: a number entry is the number, an object
/// entry is read at the map's `value`. `of` names the part or subject of the mapping in a
/// message (" of the part p"), empty for the document's.
fn numbers(map: &Value, kpi_map: &KpiMap, of: String) -> Result<BTreeMap<String, Number>, String> {
    let Value::Object(entries) = map else {
        return Err(format!("the KPI values{of} are no mapping"));
    };
    let mut out = BTreeMap::new();
    for (kpi, entry) in entries {
        let found = match entry {
            Value::Object(_) => entry.pointer(&kpi_map.value),
            other => Some(other),
        };
        let Some(Value::Number(n)) = found else {
            return Err(format!(
                "the value of the KPI {kpi}{of} at {:?} is no number",
                kpi_map.value
            ));
        };
        out.insert(kpi.clone(), n.clone());
    }
    Ok(out)
}

fn read(adapter: &CheckAdapter, result: &Value, graph: Option<&Graph>) -> Result<Findings, String> {
    let mut findings = Vec::new();
    for list in &adapter.findings {
        let entries = match result.pointer(&list.at) {
            None | Some(Value::Null) => continue,
            Some(Value::Array(entries)) => entries,
            Some(_) => return Err(format!("the answer has no list at {:?}", list.at)),
        };
        for (n, entry) in entries.iter().enumerate() {
            findings.push(
                finding(list, entry, graph)
                    .map_err(|why| format!("entry {n} of the list at {:?}: {why}", list.at))?,
            );
        }
    }
    if let Some(not_run) = &adapter.not_run {
        findings.extend(not_run_findings(not_run, result)?);
    }
    let valid = match &adapter.valid {
        Some(test) => truth(test, result)?,
        None => !findings.iter().any(|f| f.gate),
    };
    // What metaspec does not read: never gated, read after the validity.
    if let Some(graph) = graph {
        findings.extend(graph.unread.iter().map(|pointer| {
            unread(
                UNREAD_KEY,
                format!("{pointer}: metaspec does not read this key of the document."),
            )
        }));
    }
    findings.extend(unread_members(adapter, result).into_iter().map(|member| {
        unread(
            UNREAD_MEMBER,
            format!(
                "{}: metaspec does not read this member of the tool's answer.",
                pointer_of(&member)
            ),
        )
    }));
    let counts = match &adapter.counts {
        None => None,
        Some(at) => match result.pointer(at) {
            None | Some(Value::Null) => None,
            Some(Value::Object(map)) => {
                let mut counts = BTreeMap::new();
                for (rule, n) in map {
                    let n = n
                        .as_u64()
                        .ok_or_else(|| format!("the count of {rule} at {at:?} is no count"))?;
                    counts.insert(rule.clone(), n);
                }
                Some(counts)
            }
            Some(_) => return Err(format!("the answer has no mapping of counts at {at:?}")),
        },
    };
    let kpis = match &adapter.kpis {
        None => None,
        Some(at) => match result.pointer(at) {
            None | Some(Value::Null) => None,
            Some(Value::Object(map)) => {
                let mut kpis = BTreeMap::new();
                for (kpi, v) in map {
                    let Value::Number(n) = v else {
                        return Err(format!("the value of the KPI {kpi} at {at:?} is no number"));
                    };
                    kpis.insert(kpi.clone(), n.clone());
                }
                Some(kpis)
            }
            Some(_) => return Err(format!("the answer has no mapping of KPIs at {at:?}")),
        },
    };
    Ok(Findings {
        format: String::from(FINDINGS_FORMAT),
        valid,
        findings,
        counts,
        kpis,
    })
}

/// The rule of a finding about a top-level key of the document that metaspec does not read
/// ([`Graph::unread`]).
pub const UNREAD_KEY: &str = "unread_key";

/// The rule of a finding about a top-level member of the tool's answer that metaspec does not
/// read ([`unread_members`]).
pub const UNREAD_MEMBER: &str = "unread_member";

/// The rule of a finding about a part whose `nests` names a digest no document of the pack has
/// (D464): the part is drawn as a plain box.
pub const NEST_UNKNOWN: &str = "nest_unknown";

/// Whether a finding of `rule` is metaspec's own note of what it does not read
/// ([`UNREAD_KEY`], [`UNREAD_MEMBER`]) or cannot find ([`NEST_UNKNOWN`]), no rule of the pack's
/// tool: a page lists it, the rules page and the count of rules broken leave it out. A tool
/// rule of the same id is taken as one.
pub fn is_unread(rule: &str) -> bool {
    rule == UNREAD_KEY || rule == UNREAD_MEMBER || rule == NEST_UNKNOWN
}

/// A finding of metaspec's own about what it does not read: not gated, about the document.
fn unread(rule: &str, message: String) -> Finding {
    Finding {
        rule: String::from(rule),
        gate: false,
        subject: String::from("document"),
        message,
        not_run: false,
        fields: BTreeMap::new(),
        outcome: None,
    }
}

/// The pointer of a top-level member.
fn pointer_of(member: &str) -> String {
    format!("/{}", member.replace('~', "~0").replace('/', "~1"))
}

/// The first segment of a JSON pointer, unescaped; none for the empty pointer, the whole value.
fn first_segment(pointer: &str) -> Option<String> {
    let rest = pointer.strip_prefix('/')?;
    let segment = rest.split('/').next().unwrap_or_default();
    Some(segment.replace("~1", "/").replace("~0", "~"))
}

/// The top-level members of a result, in its order, that no pointer of the adapter reads (the
/// first segment of `valid`, `error`, `counts`, `kpis`, each `findings[].at`, `not_run.at` and
/// `not_run.outcome.at`) and that `ignore` does not list. None when the result is no mapping,
/// when a pointer reads the whole result, and when the answer was read through an entry of
/// `classes` ([`CheckAdapter::classed`]): such an answer is about another document.
pub fn unread_members(adapter: &CheckAdapter, result: &Value) -> Vec<String> {
    if adapter.classed {
        return Vec::new();
    }
    let Value::Object(members) = result else {
        return Vec::new();
    };
    let pointers = adapter
        .valid
        .iter()
        .map(|t| t.at.as_str())
        .chain(adapter.error.as_deref())
        .chain(adapter.counts.as_deref())
        .chain(adapter.kpis.as_deref())
        .chain(adapter.findings.iter().map(|l| l.at.as_str()))
        .chain(adapter.not_run.iter().map(|n| n.at.as_str()))
        // The outcome of the rules not run is read in the result (D612); a finding list's is
        // read in its entry, below the list's own member.
        .chain(
            adapter
                .not_run
                .iter()
                .filter_map(|n| n.outcome.as_ref()?.at()),
        );
    let mut read = Vec::new();
    for pointer in pointers {
        match first_segment(pointer) {
            Some(segment) => read.push(segment),
            None => return Vec::new(),
        }
    }
    members
        .keys()
        .filter(|k| !read.contains(k) && !adapter.ignore.contains(k))
        .cloned()
        .collect()
}

/// The findings of the rules the tool did not run: one per rule id of the list at `not_run.at`,
/// in its order, not gated, about the document. No list there (or null) is none; a list whose
/// entry is no non-empty text is an answer the adapter cannot read.
fn not_run_findings(not_run: &NotRun, result: &Value) -> Result<Vec<Finding>, String> {
    let at = &not_run.at;
    let entries = match result.pointer(at) {
        None | Some(Value::Null) => return Ok(Vec::new()),
        Some(Value::Array(entries)) => entries,
        Some(_) => return Err(format!("the answer has no list of rules not run at {at:?}")),
    };
    let message = not_run.message.as_deref().unwrap_or(NOT_RUN_MESSAGE);
    let outcome = not_run.outcome.as_ref().and_then(|map| map.of(result));
    entries
        .iter()
        .enumerate()
        .map(|(n, entry)| match entry {
            Value::String(rule) if !rule.is_empty() => Ok(Finding {
                rule: rule.clone(),
                gate: false,
                subject: String::from("document"),
                message: message.to_string(),
                not_run: true,
                fields: BTreeMap::new(),
                outcome,
            }),
            _ => Err(format!(
                "entry {n} of the list of rules not run at {at:?} is no rule id"
            )),
        })
        .collect()
}

fn finding(list: &FindingList, entry: &Value, graph: Option<&Graph>) -> Result<Finding, String> {
    let rule = template(&list.rule, entry)?;
    let gate = match &list.gate {
        Gate::Always(gate) => *gate,
        Gate::When(test) => truth(test, entry)?,
    };
    let message = template(&list.message, entry)?;
    let (subject, message) = match &list.subject {
        SubjectMap::Document(_) => (String::from("document"), message),
        SubjectMap::Rule(rule) => subject(rule, entry, message, graph)?,
    };
    // A pointer the entry lacks, or one at no scalar, leaves its field out.
    let fields = list
        .fields
        .iter()
        .filter_map(|(name, at)| {
            let text = match entry.pointer(at)? {
                Value::String(s) => s.clone(),
                Value::Number(n) => n.to_string(),
                Value::Bool(b) => b.to_string(),
                _ => return None,
            };
            Some((name.clone(), text))
        })
        .collect();
    let outcome = list.outcome.as_ref().and_then(|map| map.of(entry));
    // An outcome is no break: a finding with one never gates (D611).
    if let (Some(outcome), true) = (outcome, gate) {
        return Err(format!(
            "the finding is gated and its outcome is {}",
            outcome.word()
        ));
    }
    Ok(Finding {
        rule,
        gate,
        subject,
        message,
        not_run: false,
        fields,
        outcome,
    })
}

fn subject(
    rule: &SubjectRule,
    entry: &Value,
    message: String,
    graph: Option<&Graph>,
) -> Result<(String, String), String> {
    let id = template(&rule.id, entry)?;
    let kind = if id.is_empty() {
        SubjectKind::Document
    } else if let Some(kind) = &rule.kind {
        let value = template(kind, entry)?;
        rule.kinds
            .get(&value)
            .copied()
            .unwrap_or(SubjectKind::Document)
    } else if let Some(text) = &rule.link_when_contains {
        if id.contains(text.as_str()) {
            SubjectKind::Link
        } else {
            SubjectKind::Part
        }
    } else {
        SubjectKind::Part
    };
    // A tool writes a link without `carries` with the empty text, `<from>-><to>:`; the graph's
    // id of that link writes it `?`.
    let id = match graph {
        Some(g)
            if kind == SubjectKind::Link
                && id.ends_with(':')
                && !g.links.iter().any(|l| l.id == id) =>
        {
            let carriesless = format!("{id}?");
            if g.links
                .iter()
                .any(|l| l.id == carriesless && l.carries.is_none())
            {
                carriesless
            } else {
                id
            }
        }
        _ => id,
    };
    let known = |kind: SubjectKind| match (graph, kind) {
        (Some(g), SubjectKind::Part) => g.parts.iter().any(|p| p.id == id),
        (Some(g), SubjectKind::Link) => g.links.iter().any(|l| l.id == id),
        _ => true,
    };
    if rule.unknown == Unknown::Document && kind != SubjectKind::Document && !known(kind) {
        let named = graph.is_some_and(|g| g.name == id);
        let message = if named {
            message
        } else {
            format!("{id}: {message}")
        };
        return Ok((String::from("document"), message));
    }
    Ok(match kind {
        SubjectKind::Part => (format!("part:{id}"), message),
        SubjectKind::Link => (format!("link:{id}"), message),
        SubjectKind::Document => (String::from("document"), message),
    })
}

/// The truth of a test: the boolean at its pointer, or whether the value there equals
/// `equals`.
fn truth(test: &Test, value: &Value) -> Result<bool, String> {
    let found = value.pointer(&test.at);
    match (&test.equals, found) {
        (Some(want), found) => Ok(found == Some(want)),
        (None, Some(Value::Bool(b))) => Ok(*b),
        (None, _) => Err(format!("no true or false at {:?}", test.at)),
    }
}

/// Fills a template: `{<JSON pointer>}` stands for the text at that pointer in `value` (a
/// number or a boolean is written out); any other character is kept.
pub fn template(text: &str, value: &Value) -> Result<String, String> {
    let mut out = String::new();
    let mut rest = text;
    while let Some(start) = rest.find("{/") {
        out.push_str(&rest[..start]);
        let after = &rest[start + 1..];
        let Some(end) = after.find('}') else {
            return Err(format!("the template {text:?} has an open brace"));
        };
        let pointer = &after[..end];
        match value.pointer(pointer) {
            Some(Value::String(s)) => out.push_str(s),
            Some(Value::Number(n)) => out.push_str(&n.to_string()),
            Some(Value::Bool(b)) => out.push_str(if *b { "true" } else { "false" }),
            _ => return Err(format!("no text at {pointer:?}")),
        }
        rest = &after[end + 1..];
    }
    out.push_str(rest);
    Ok(out)
}
