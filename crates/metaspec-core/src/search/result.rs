//! The result of a search, `metaspec-result/1` (`schema/metaspec-result-1.schema.json`), and
//! the patch of a variant, `metaspec-patch/1` (`schema/metaspec-patch-1.schema.json`).
//!
//! A result names the pack, the document and its digest, holds the score of the original
//! document (the baseline), the variants the search evaluated (`v1`, `v2`, ... in evaluation
//! order), each a patch from the original document and a score with its verdicts against the
//! baseline, the trace and why the search stopped. [`read`] and [`write`] validate a result
//! against the result schema, each patch against the patch schema, each score against
//! `metaspec-score/1` and its findings against `metaspec-findings/1`, then the rules no schema
//! states ([`validate`]); an issue names the member it refuses as a JSON pointer.

use crate::report::Issue;
use crate::search::order::{self, Order};
use crate::search::score::{self, Score};
use crate::tool::{self, CheckState};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};

/// The format of a result.
pub const FORMAT: &str = "metaspec-result/1";

/// The schema of a result.
pub const SCHEMA: &str = include_str!("../../../../schema/metaspec-result-1.schema.json");

/// The format of a patch.
pub const PATCH_FORMAT: &str = "metaspec-patch/1";

/// The schema of a patch.
pub const PATCH_SCHEMA: &str = include_str!("../../../../schema/metaspec-patch-1.schema.json");

/// The run that wrote a result.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Verb {
    Search,
}

/// One result of a search.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SearchResult {
    pub format: String,
    pub pack: String,
    /// The path of the document inside the pack.
    pub document: String,
    /// `sha256:` and the digest of the document as read.
    pub digest: String,
    pub verb: Verb,
    pub baseline: Baseline,
    pub seed: Option<u64>,
    pub budget: u64,
    pub deadline_seconds: u64,
    /// The wall clock of the whole search, in seconds; written by every search, absent in a
    /// result of an older writer.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub time_limit_seconds: Option<u64>,
    /// The strategy of the search; absent means `enumerate`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub strategy: Option<Strategy>,
    /// The width of a beam search: present when `strategy` is `beam` and only then; the schema
    /// refuses any other pairing.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub beam_width: Option<u64>,
    /// What `front`, `best` and the moves compare feasible candidates by: `distance` in a search
    /// with a reference, and only then; absent means dominance over the KPIs ([`Order::Kpis`]).
    /// Goes with `reference`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub order: Option<Order>,
    /// The reference each simulation was compared with; present with `order` and only then.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reference: Option<Reference>,
    /// The number of tool runs the search used.
    pub runs: u64,
    pub variants: Vec<Variant>,
    pub trace: Vec<Step>,
    pub stop: Stop,
    /// The id of the best variant ([`order::rank_by`] in the result's [`SearchResult::order`]);
    /// absent when there is none, or in a result of an older writer.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub best: Option<String>,
    /// The non-dominated candidates ([`order::rank_by`]): variant ids, and [`order::BASELINE`] for
    /// the baseline, in evaluation order; written by every search, absent in a result of an older
    /// writer.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub front: Option<Vec<String>>,
}

impl SearchResult {
    /// The order of the result: its `order`, or [`Order::Kpis`] without one.
    pub fn order(&self) -> Order {
        self.order.unwrap_or(Order::Kpis)
    }
}

/// The reference of a search ranked by distance, the member `reference` of `metaspec-result/1`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Reference {
    /// The path of the reference inside the pack.
    pub path: String,
    /// `sha256:` and the digest of the reference as read when the search started.
    pub digest: String,
}

/// The strategy of a search, the member `strategy` of `metaspec-result/1`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Strategy {
    Enumerate,
    HillClimb,
    Beam,
}

/// The original document.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Baseline {
    pub score: Score,
}

/// One candidate the search evaluated.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Variant {
    pub id: String,
    /// The edits from the original document to the variant.
    pub edits: Patch,
    pub score: Score,
}

impl Variant {
    /// A variant whose score carries its verdicts against the baseline's when its check ran,
    /// and none when it did not.
    pub fn new(id: &str, edits: Patch, baseline: &Score, mut score: Score) -> Variant {
        score.verdicts =
            (score.state == CheckState::Ran).then(|| score::verdicts(baseline, &score));
        Variant {
            id: id.to_string(),
            edits,
            score,
        }
    }
}

/// One evaluation of the trace.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Step {
    pub eval: u64,
    pub variant: String,
}

/// Why the search stopped. `reason` is one of the words the schema lists.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Stop {
    pub reason: String,
    pub evaluated: u64,
}

/// An ordered list of edits, `metaspec-patch/1`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Patch {
    pub format: String,
    pub edits: Vec<Edit>,
}

/// One edit, tagged by `op`: the variants of `metaspec.drafts.Edit`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "op", rename_all = "snake_case")]
pub enum Edit {
    AddPart {
        part: String,
        block: String,
        fields: Map<String, Value>,
    },
    RemovePart {
        part: String,
    },
    /// A path that is a marked place sets the marker's value and keeps its vary.
    SetField {
        subject: String,
        path: String,
        value: Value,
    },
    AddLink {
        from: String,
        to: String,
        carries: String,
        fields: Map<String, Value>,
    },
    RemoveLink {
        link: String,
    },
    Move {
        part: String,
        /// `in` or `per`.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        kind: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        into: Option<String>,
    },
    Mark {
        subject: String,
        path: String,
        vary: Value,
    },
    Unmark {
        subject: String,
        path: String,
    },
    SetBorder {
        parts: Vec<String>,
    },
    PackVerb {
        verb: String,
        arguments: Value,
    },
}

/// The digest a result names of its document: `sha256:` and the SHA-256 of its bytes as read.
pub fn digest(bytes: &[u8]) -> String {
    let hex: String = Sha256::digest(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();
    format!("sha256:{hex}")
}

/// Reads a result: JSON, valid against the schemas, then decoded.
pub fn read(text: &str) -> Result<SearchResult, Vec<Issue>> {
    let value: Value = serde_json::from_str(text)
        .map_err(|e| vec![Issue::new("result_invalid", "/", format!("at /: {e}"))])?;
    validate(&value)?;
    serde_json::from_value(value)
        .map_err(|e| vec![Issue::new("result_invalid", "/", format!("at /: {e}"))])
}

/// Writes a result as pretty JSON with a final newline, after it is validated.
pub fn write(result: &SearchResult) -> Result<String, Vec<Issue>> {
    let value = serde_json::to_value(result).expect("a result is JSON");
    validate(&value)?;
    let mut text = serde_json::to_string_pretty(&value).expect("a result is JSON");
    text.push('\n');
    Ok(text)
}

/// Validates a result against `metaspec-result/1`, each variant's edits against
/// `metaspec-patch/1`, each score against `metaspec-score/1` and its findings against
/// `metaspec-findings/1`. Then, in this order and each only when all before it pass:
/// - an integer member is written as an integer: a number with a fraction or an exponent
///   (`3.0`, `1e20`, `-0.0`), which a JSON Schema `integer` admits, is refused;
/// - the n-th variant's id is `v<n>`; the first one that is not is refused;
/// - the verdicts of each variant whose check ran are those of [`score::verdicts`] against the
///   baseline: each missing, extra or different verdict is refused;
/// - the `gate_failed` and `feasible` of each variant that records either are those of
///   [`score::gate`] against the baseline: each different one is refused;
/// - the `front` and `best` of a result that records either are those of [`order::rank_by`] in
///   the result's order over the variants judged afresh by [`score::gate`]: each different one
///   is refused.
pub fn validate(value: &Value) -> Result<(), Vec<Issue>> {
    let mut issues = schema_issues(value);
    if issues.is_empty() {
        issues = written_floats(value);
    }
    if issues.is_empty() {
        let result: SearchResult = serde_json::from_value(value.clone())
            .map_err(|e| vec![Issue::new("result_invalid", "/", format!("at /: {e}"))])?;
        issues = ids(&result);
        if issues.is_empty() {
            issues = verdicts(&result);
        }
        if issues.is_empty() {
            issues = gates(&result);
        }
        if issues.is_empty() {
            issues = ranking(&result);
        }
    }
    if issues.is_empty() {
        Ok(())
    } else {
        Err(issues)
    }
}

/// The violations of the schemas.
fn schema_issues(value: &Value) -> Vec<Issue> {
    let mut issues = against(SCHEMA, value, "", "result_invalid");
    let mut score = |at: String, s: &Value| {
        issues.extend(against(score::SCHEMA, s, &at, "score_invalid"));
        if let Some(findings) = s.get("findings") {
            issues.extend(against(
                tool::FINDINGS_SCHEMA,
                findings,
                &format!("{at}/findings"),
                "findings_invalid",
            ));
        }
    };
    if let Some(s) = value.pointer("/baseline/score") {
        score(String::from("/baseline/score"), s);
    }
    let variants = value.get("variants").and_then(Value::as_array);
    for (n, v) in variants.into_iter().flatten().enumerate() {
        if let Some(s) = v.get("score") {
            score(format!("/variants/{n}/score"), s);
        }
    }
    for (n, v) in variants.into_iter().flatten().enumerate() {
        if let Some(edits) = v.get("edits") {
            let at = format!("/variants/{n}/edits");
            issues.extend(against(PATCH_SCHEMA, edits, &at, "patch_invalid"));
        }
    }
    issues
}

/// The integer members written with a fraction or an exponent. Each number that is not held
/// as an integer is replaced by 0.5, which only a member of type `integer` refuses, and the
/// schemas are asked again; a refusal at a replaced number names such a member.
fn written_floats(value: &Value) -> Vec<Issue> {
    fn probe(value: &mut Value, at: String, replaced: &mut BTreeMap<String, String>) {
        match value {
            Value::Number(n) if !n.is_i64() && !n.is_u64() => {
                replaced.insert(at, n.to_string());
                *value = Value::from(0.5);
            }
            Value::Array(items) => {
                for (k, item) in items.iter_mut().enumerate() {
                    probe(item, format!("{at}/{k}"), replaced);
                }
            }
            Value::Object(map) => {
                for (key, item) in map.iter_mut() {
                    probe(item, member(&at, key), replaced);
                }
            }
            _ => {}
        }
    }
    let mut probed = value.clone();
    let mut replaced = BTreeMap::new();
    probe(&mut probed, String::new(), &mut replaced);
    if replaced.is_empty() {
        return Vec::new();
    }
    let at: BTreeSet<String> = schema_issues(&probed)
        .into_iter()
        .map(|i| i.subject)
        .filter(|s| replaced.contains_key(s))
        .collect();
    at.into_iter()
        .map(|s| {
            let message = format!(
                "at {s}: {} is an integer written with a fraction or an exponent",
                replaced[&s]
            );
            Issue::new("result_invalid", s, message)
        })
        .collect()
}

/// The first variant whose id is not `v<n>`, n its place from 1.
fn ids(result: &SearchResult) -> Vec<Issue> {
    result
        .variants
        .iter()
        .enumerate()
        .find(|(n, v)| v.id != format!("v{}", n + 1))
        .map(|(n, v)| {
            let at = format!("/variants/{n}/id");
            let message = format!(
                "at {at}: the variant at place {} is v{}, not {}",
                n + 1,
                n + 1,
                v.id
            );
            vec![Issue::new("result_invalid", at, message)]
        })
        .unwrap_or_default()
}

/// The verdicts of each variant whose check ran that are not those of [`score::verdicts`]
/// against the baseline: missing, extra or different, each named by its pointer.
fn verdicts(result: &SearchResult) -> Vec<Issue> {
    let word = |v: Option<&score::Verdict>| {
        v.map(|v| serde_json::to_value(v).expect("a verdict is JSON"))
            .and_then(|v| v.as_str().map(String::from))
            .unwrap_or_else(|| String::from("none"))
    };
    let mut issues = Vec::new();
    for (n, v) in result.variants.iter().enumerate() {
        if v.score.state != CheckState::Ran {
            continue;
        }
        let computed = score::verdicts(&result.baseline.score, &v.score);
        let recorded = v.score.verdicts.clone().unwrap_or_default();
        let ids: BTreeSet<&String> = computed.keys().chain(recorded.keys()).collect();
        for id in ids {
            let (c, r) = (computed.get(id), recorded.get(id));
            if c != r {
                let at = member(&format!("/variants/{n}/score/verdicts"), id);
                let message = format!(
                    "at {at}: compare against the baseline gives {}, the result has {}",
                    word(c),
                    word(r)
                );
                issues.push(Issue::new("result_invalid", at, message));
            }
        }
    }
    issues
}

/// The `gate_failed` and `feasible` of each variant that are not those [`score::gate`] writes
/// against the baseline, each named by its pointer. A variant that records neither was written
/// before the gate test and is passed over.
fn gates(result: &SearchResult) -> Vec<Issue> {
    let ids = |f: &Option<Vec<String>>| {
        f.as_ref()
            .map_or_else(|| String::from("none"), |f| format!("[{}]", f.join(", ")))
    };
    let truth = |f: Option<bool>| f.map_or_else(|| String::from("none"), |f| f.to_string());
    let mut issues = Vec::new();
    for (n, v) in result.variants.iter().enumerate() {
        if v.score.gate_failed.is_none() && v.score.feasible.is_none() {
            continue;
        }
        let mut computed = v.score.clone();
        score::gate(&result.baseline.score, &mut computed);
        let at = |m: &str| member(&format!("/variants/{n}/score"), m);
        if computed.gate_failed != v.score.gate_failed {
            let at = at("gate_failed");
            let message = format!(
                "at {at}: the gate test against the baseline gives {}, the result has {}",
                ids(&computed.gate_failed),
                ids(&v.score.gate_failed)
            );
            issues.push(Issue::new("result_invalid", at, message));
        }
        if computed.feasible != v.score.feasible {
            let at = at("feasible");
            let message = format!(
                "at {at}: the gate test against the baseline gives {}, the result has {}",
                truth(computed.feasible),
                truth(v.score.feasible)
            );
            issues.push(Issue::new("result_invalid", at, message));
        }
    }
    issues
}

/// The `front` and `best` of a result that are not those of [`order::rank_by`] in the result's
/// order ([`SearchResult::order`]) over the variants judged afresh by [`score::gate`] against the
/// baseline, each named by its pointer: a variant that records no gate test is not taken as
/// feasible on its word. A result that records neither `front` nor `best` was written before
/// the order and is passed over.
fn ranking(result: &SearchResult) -> Vec<Issue> {
    if result.front.is_none() && result.best.is_none() {
        return Vec::new();
    }
    let baseline = &result.baseline.score;
    let judged: Vec<Variant> = result
        .variants
        .iter()
        .map(|v| {
            let mut v = v.clone();
            score::gate(baseline, &mut v.score);
            v
        })
        .collect();
    let computed = order::rank_by(result.order(), baseline, &judged);
    let mut issues = Vec::new();
    let front = |f: Option<&Vec<String>>| {
        f.map_or_else(|| String::from("none"), |f| format!("[{}]", f.join(", ")))
    };
    if result.front.as_ref() != Some(&computed.front) {
        let message = format!(
            "at /front: the order gives {}, the result has {}",
            front(Some(&computed.front)),
            front(result.front.as_ref())
        );
        issues.push(Issue::new("result_invalid", "/front", message));
    }
    if result.best != computed.best {
        let best = |b: &Option<String>| b.clone().unwrap_or_else(|| String::from("none"));
        let message = format!(
            "at /best: the order gives {}, the result has {}",
            best(&computed.best),
            best(&result.best)
        );
        issues.push(Issue::new("result_invalid", "/best", message));
    }
    issues
}

/// The violations of a schema by a value found at the pointer `at`, each naming the member it
/// refuses: a missing or unexpected property is named by its own pointer.
fn against(schema: &str, value: &Value, at: &str, code: &str) -> Vec<Issue> {
    let schema: Value = serde_json::from_str(schema).expect("a schema of metaspec is JSON");
    let validator = jsonschema::validator_for(&schema).expect("a schema of metaspec compiles");
    validator
        .iter_errors(value)
        .flat_map(|error| {
            let base = format!("{at}{}", error.instance_path());
            let members: Vec<String> = match error.kind() {
                jsonschema::error::ValidationErrorKind::Required { property } => {
                    vec![member(&base, property.as_str().unwrap_or_default())]
                }
                jsonschema::error::ValidationErrorKind::AdditionalProperties { unexpected } => {
                    unexpected.iter().map(|p| member(&base, p)).collect()
                }
                _ => vec![base],
            };
            members
                .into_iter()
                .map(|m| {
                    let m = if m.is_empty() { String::from("/") } else { m };
                    Issue::new(code, m.clone(), format!("at {m}: {error}"))
                })
                .collect::<Vec<_>>()
        })
        .collect()
}

/// The pointer of a property of the member at `base`.
fn member(base: &str, property: &str) -> String {
    format!("{base}/{}", property.replace('~', "~0").replace('/', "~1"))
}
