//! The adapter of a verb: what the manifest declares about a pack's tool, applied to one run.
//!
//! A pack's tool answers in the pack's own format. The manifest says where in that answer the
//! result of a document is, how it says valid, which lists hold findings and how one entry maps
//! to a finding (`crate::manifest::CheckAdapter`); for a simulation, where its KPI values are
//! (`crate::manifest::SimulateAdapter`). This module applies that mapping; it knows no pack.

use crate::graph::Graph;
use crate::manifest::{
    Batch, CheckAdapter, FindingList, Gate, KpiMap, NOT_RUN_MESSAGE, NotRun, SimulateAdapter,
    SubjectKind, SubjectMap, SubjectRule, Test, Unknown,
};
use crate::tool::{FINDINGS_FORMAT, Finding, Findings, findings as validate_findings};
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
/// metaspec drew it; a subject rule with `unknown: document` looks its ids up in it.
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
/// the run. `valid` false refuses the run; the mapping at `kpis` is required and the one at
/// `per_part` optional; an entry whose value is no number fails the run.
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
        Some(map @ Value::Object(_)) => numbers(map, &adapter.kpis, "")?,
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
                    per_part.insert(part.clone(), numbers(values, parts, part)?);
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
    Ok(Some(Values { kpis, per_part }))
}

/// The numbers of a mapping from a KPI id to a value: a number entry is the number, an object
/// entry is read at the map's `value`. `part` names the part of a mapping per part, empty for
/// the document's.
fn numbers(map: &Value, kpi_map: &KpiMap, part: &str) -> Result<BTreeMap<String, Number>, String> {
    let of = if part.is_empty() {
        String::new()
    } else {
        format!(" of the part {part}")
    };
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
    Ok(Finding {
        rule,
        gate,
        subject,
        message,
        not_run: false,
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
