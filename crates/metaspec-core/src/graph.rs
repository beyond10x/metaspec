//! One composed document as a graph, format `metaspec-graph/1`, read from a `parts-links/1`
//! document by the generic reader.
//!
//! A `parts-links/1` document has `parts` (a mapping from a name to a part with a field
//! `block`, or the fields the manifest's `blocks.field` names), `links` (a list of `{from, to,
//! carries, ...}`), `border` (names of parts), and marked places written `{value, vary}`. The reader executes nothing and implements no rule:
//! what it cannot read it leaves out of the graph, and the pack's tool says what is wrong. A
//! top-level key it does not read is listed in [`Graph::unread`] by its pointer. Each value of a
//! part field the class's `refs` names is one more link after those of `links`, its `added_by`
//! the field.

use crate::manifest::{DEFAULT_BLOCK_FIELD, DocumentClass, Ref};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use std::collections::{BTreeMap, HashSet};

/// The format name of a graph.
pub const FORMAT: &str = "metaspec-graph/1";

/// The schema of a graph.
pub const SCHEMA: &str = include_str!("../../../schema/metaspec-graph-1.schema.json");

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Graph {
    pub format: String,
    /// The path of the document relative to the pack.
    pub document: String,
    pub class: String,
    /// The document's name: the value of the key the class names, else the file's stem.
    pub name: String,
    pub parts: Vec<Part>,
    pub links: Vec<Link>,
    /// One group per part and word (`in`, `per`) by which it contains other parts.
    pub groups: Vec<Group>,
    /// The names the document's `border` lists, as written.
    pub border: Vec<String>,
    /// Marked places outside the parts and links, by their path in the document.
    pub markers: Vec<Marker>,
    /// The JSON pointer of each top-level key of the document that metaspec does not read, in
    /// document order: every key but `format`, `summary`, `parts`, `links`, `border`, the key
    /// the class names and the keys of the class's `ignore`, that holds no marker. The check
    /// turns each into a finding `unread_key` that does not gate.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub unread: Vec<String>,
    /// The sequences the document lists at the class's `sequences.at`, in its order. Not written
    /// when empty.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub sequences: Vec<Sequence>,
    /// The part field the class's `nests` names, which holds the digest in each part's `nests`
    /// (D544): the one field `diff::compare` leaves out when it compares the documents two parts
    /// nest. Not written (the class names it), so a graph read back from its JSON has none.
    #[serde(skip)]
    pub nests_field: Option<String>,
}

/// One sequence of a document: its name, the part it starts at, and its steps in the order of
/// the path, each a link reference as written (`<from>-><to>` or a link's id,
/// `<from>-><to>:<carries>`); [`Graph::steps_of`] resolves them. A step that names no link is
/// kept as written.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Sequence {
    pub name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub start: Option<String>,
    pub steps: Vec<String>,
}

/// The ends of a link reference `<from>-><to>` or `<from>-><to>:<carries>`; none for a text
/// without `->` or with an empty end.
pub fn step_ends(step: &str) -> Option<(&str, &str)> {
    let (from, rest) = step.split_once("->")?;
    let to = rest.split_once(':').map_or(rest, |(to, _)| to);
    (!from.is_empty() && !to.is_empty()).then_some((from, to))
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Part {
    pub id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub block: Option<String>,
    /// The part's field `kind`, when it is one text.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kind: Option<String>,
    /// Every field but `block` (kept when the manifest's `blocks.field` does not list it), a
    /// marked place read as its value.
    pub fields: Map<String, Value>,
    /// The part this part sits in (`contain: { in: <field> }`); a part may also have `per`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub inside: Option<String>,
    /// The part this part exists once per instance of (`contain: { per: <field> }`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub per: Option<String>,
    pub on_border: bool,
    pub markers: Vec<Marker>,
    /// The digest of the document this part nests: the text of the part field the class's
    /// `nests` names (see [`crate::manifest::Nests`]), none when that text is empty. The field
    /// stays in `fields` too.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub nests: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Link {
    /// `<from>-><to>:<carries>`, `?` for a missing end or name; the n-th repeat of the same
    /// text gets `#<n>` appended.
    pub id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub from: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub to: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub carries: Option<String>,
    /// Every key but `from`, `to` and `carries`, a marked place read as its value.
    pub fields: Map<String, Value>,
    /// What added a link the document does not write: the `field` of the class's `refs` entry
    /// whose value made it (see [`crate::manifest::Ref`]); none for a link of `links`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub added_by: Option<String>,
    pub markers: Vec<Marker>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Group {
    /// The containing part.
    pub id: String,
    /// `in` or `per`.
    pub contain: String,
    /// The parts it contains directly, in the order of the document.
    pub members: Vec<String>,
}

/// A place a search may change: `{value, vary}` in the document.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Marker {
    /// The field's path below its part or link, or below the document for a marker of the
    /// graph; keys joined with `.`, list positions as numbers.
    pub path: String,
    pub value: Value,
    pub vary: Value,
}

impl Graph {
    pub fn part(&self, id: &str) -> Option<&Part> {
        self.parts.iter().find(|p| p.id == id)
    }

    pub fn link(&self, id: &str) -> Option<&Link> {
        self.links.iter().find(|l| l.id == id)
    }

    /// The link each step of `sequence` names, in the order of its steps (D217, D244): among
    /// the links the document writes (no `added_by`), the link whose id is the step; else the
    /// links from the step's `<from>` to its `<to>` ([`step_ends`]) that carry its `<carries>`
    /// when it names one, when they are exactly one. None when no link is the step or several
    /// are.
    pub fn steps_of(&self, sequence: &Sequence) -> Vec<Option<&Link>> {
        sequence
            .steps
            .iter()
            .map(|step| {
                let written = || self.links.iter().filter(|l| l.added_by.is_none());
                written().find(|l| l.id == *step).or_else(|| {
                    let (from, to) = step_ends(step)?;
                    let carries = step.split_once("->")?.1.split_once(':').map(|(_, c)| c);
                    let mut named = written().filter(|l| {
                        l.from.as_deref() == Some(from)
                            && l.to.as_deref() == Some(to)
                            && carries.is_none_or(|c| l.carries.as_deref() == Some(c))
                    });
                    let one = named.next()?;
                    named.next().is_none().then_some(one)
                })
            })
            .collect()
    }
}

/// A marked place as written: a mapping of exactly `value` and `vary`, `vary` in one of the
/// forms [`range`] reads.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Marked {
    pub value: Value,
    pub vary: Value,
}

/// The most values the range form `{min, max, step}` of `vary` gives.
pub const MAX_RANGE: usize = 100_000;

/// A mapping of exactly `value` and `vary`: its marked place, or why it is none (`vary` is in
/// neither form [`range`] reads). None for any other value.
pub fn marking(value: &Value) -> Option<Result<Marked, String>> {
    let Value::Object(map) = value else {
        return None;
    };
    let (Some(v), Some(vary), 2) = (map.get("value"), map.get("vary"), map.len()) else {
        return None;
    };
    Some(range(v, vary).map(|_| Marked {
        value: v.clone(),
        vary: vary.clone(),
    }))
}

/// The value and the range of a marked place; none for any other value, and for a mapping of
/// `value` and `vary` whose `vary` is in neither form.
pub fn marked(value: &Value) -> Option<Marked> {
    marking(value)?.ok()
}

/// Whether a value is a marked place (see [`marked`]).
pub fn is_marker(value: &Value) -> bool {
    marked(value).is_some()
}

/// The values a marked place may take, or why `vary` is in neither form:
/// - a non-empty list of values of any JSON type, as written, each value once ([`same`]);
/// - a mapping of `min`, `max` and optionally `step` and nothing else, each a number, or each a
///   text of a number and the same unit suffix of letters or `%` (`2`, `0.5`, `3s`), `step`
///   above 0, `min` not above `max`: `min`, `min + step`, ... up to `max`, counted exactly in
///   decimal, with as many decimals as `min` and `step` have; a value equal to `min` or `max` is
///   written as that bound is. Without `step` the step is 1 in the unit of `min` (`1`, `1s`;
///   D96: real documents write `{min, max}`). A text with more than one suffix (a compound
///   unit, `1h30m`, `2m/s`) is not read. The range of a mapping has at most [`MAX_RANGE`]
///   values, the original value included.
///
/// `value` is always in the range: when no entry is the same, it is inserted before the first
/// greater entry when it and every entry are numbers, else appended.
pub fn range(value: &Value, vary: &Value) -> Result<Vec<Value>, String> {
    let (mut values, mapping) = match vary {
        Value::Array(items) if items.is_empty() => {
            return Err(String::from("vary is an empty list"));
        }
        Value::Array(items) => {
            let mut seen = std::collections::HashSet::new();
            let once: Vec<Value> = items
                .iter()
                .filter(|v| seen.insert(key(v)))
                .cloned()
                .collect();
            (once, false)
        }
        Value::Object(map) => (stepped(map)?, true),
        other => {
            return Err(format!(
                "vary is {}, neither a list nor {{min, max, step}}",
                kind_of(other)
            ));
        }
    };
    if !values.iter().any(|v| same(v, value)) {
        let at = match value.as_f64() {
            Some(x) if values.iter().all(Value::is_number) => values
                .iter()
                .position(|v| v.as_f64().is_some_and(|y| y > x))
                .unwrap_or(values.len()),
            _ => values.len(),
        };
        values.insert(at, value.clone());
    }
    if mapping && values.len() > MAX_RANGE {
        return Err(format!(
            "the range has more than {MAX_RANGE} values with the original value"
        ));
    }
    Ok(values)
}

/// Whether two values are the same: two numbers by their value, two texts of a number and a
/// unit suffix by their number and unit (`1s` and `1.0s`), anything else as JSON.
pub fn same(a: &Value, b: &Value) -> bool {
    key(a) == key(b)
}

/// The key [`same`] compares.
fn key(value: &Value) -> String {
    match value {
        Value::Number(n) => match Decimal::of_number(n) {
            Some(d) => format!("n{}", d.key()),
            None => format!("j{value}"),
        },
        Value::String(text) => match Decimal::lead(text) {
            Some((d, unit)) if is_unit(unit) => format!("u{}|{unit}", d.key()),
            _ => format!("s{text}"),
        },
        other => format!("j{other}"),
    }
}

fn is_unit(text: &str) -> bool {
    text.chars().all(|c| c.is_ascii_alphabetic() || c == '%')
}

fn kind_of(value: &Value) -> &'static str {
    match value {
        Value::Null => "null",
        Value::Bool(_) => "a boolean",
        Value::Number(_) => "a number",
        Value::String(_) => "a text",
        Value::Array(_) => "a list",
        Value::Object(_) => "a mapping",
    }
}

/// A number as written: its digits times ten to `power`.
#[derive(Debug, Clone)]
struct Decimal {
    negative: bool,
    digits: String,
    power: i64,
}

impl Decimal {
    /// `-? digits (. digits)?` at the start of `text`, and the rest of it.
    fn lead(text: &str) -> Option<(Decimal, &str)> {
        let b = text.as_bytes();
        let negative = b.first() == Some(&b'-');
        let start = usize::from(negative);
        let mut i = start;
        while i < b.len() && b[i].is_ascii_digit() {
            i += 1;
        }
        if i == start {
            return None;
        }
        let mut digits = text[start..i].to_string();
        let mut power = 0i64;
        if i + 1 < b.len() && b[i] == b'.' && b[i + 1].is_ascii_digit() {
            let from = i + 1;
            i = from;
            while i < b.len() && b[i].is_ascii_digit() {
                i += 1;
            }
            digits.push_str(&text[from..i]);
            power = -((i - from) as i64);
        }
        Some((
            Decimal {
                negative,
                digits,
                power,
            },
            &text[i..],
        ))
    }

    /// A JSON number as serde_json writes it, an exponent included (`1e-6`).
    fn of_number(n: &serde_json::Number) -> Option<Decimal> {
        let text = n.to_string();
        let (mut d, rest) = Decimal::lead(&text)?;
        if !rest.is_empty() {
            let exponent = rest.strip_prefix(['e', 'E'])?;
            let exponent = exponent.strip_prefix('+').unwrap_or(exponent);
            d.power = d.power.checked_add(exponent.parse::<i64>().ok()?)?;
        }
        Some(d)
    }

    /// The decimals as written: the fraction's length minus the exponent, at least 0.
    fn decimals(&self) -> i64 {
        (-self.power).max(0)
    }

    /// The number times ten to `scale`, when that is a whole number that fits.
    fn scaled(&self, scale: i64) -> Option<i128> {
        let shift = u32::try_from(self.power.checked_add(scale)?).ok()?;
        let digits = self.digits.trim_start_matches('0');
        let m: i128 = if digits.is_empty() {
            0
        } else {
            digits.parse().ok()?
        };
        let m = m.checked_mul(10i128.checked_pow(shift)?)?;
        Some(if self.negative { -m } else { m })
    }

    /// The same number for the same key: no leading or trailing zeros, no sign of zero.
    fn key(&self) -> String {
        let mut digits = self.digits.trim_start_matches('0').to_string();
        let mut power = self.power;
        while digits.ends_with('0') {
            digits.pop();
            power += 1;
        }
        if digits.is_empty() {
            return String::from("0");
        }
        let sign = if self.negative { "-" } else { "" };
        format!("{sign}{digits}e{power}")
    }
}

/// The text of `value / 10^scale` with `decimals` decimals (`scale` at least `decimals`, and
/// `value` a whole multiple of `10^(scale - decimals)`); never `-0`.
fn decimal_text(value: i128, scale: i64, decimals: i64) -> String {
    let drop = 10i128.pow((scale - decimals) as u32);
    let v = value / drop;
    let mut text = v.unsigned_abs().to_string();
    let d = decimals as usize;
    if d > 0 {
        if text.len() <= d {
            text = format!("{}{text}", "0".repeat(d + 1 - text.len()));
        }
        text.insert(text.len() - d, '.');
    }
    if v < 0 {
        text.insert(0, '-');
    }
    text
}

/// One bound of a range: its number, its unit suffix (none for a number) and whether it is a
/// JSON integer.
struct Bound {
    number: Decimal,
    unit: Option<String>,
    integer: bool,
}

fn bound(key: &str, value: &Value) -> Result<Bound, String> {
    match value {
        Value::Number(n) => Ok(Bound {
            number: Decimal::of_number(n).ok_or_else(|| format!("{key} {n} is not read"))?,
            unit: None,
            integer: n.is_i64() || n.is_u64(),
        }),
        Value::String(text) => {
            let (number, unit) =
                Decimal::lead(text).ok_or_else(|| format!("{key} `{text}` is no number"))?;
            if !is_unit(unit) {
                return Err(format!(
                    "{key} `{text}` has a compound unit, which is not read"
                ));
            }
            Ok(Bound {
                number,
                unit: Some(unit.to_string()),
                integer: false,
            })
        }
        other => Err(format!(
            "{key} is {}, neither a number nor a text of one",
            kind_of(other)
        )),
    }
}

/// The values of the range form `{min, max, step}`, counted in whole numbers of the smallest
/// decimal any bound writes.
fn stepped(map: &Map<String, Value>) -> Result<Vec<Value>, String> {
    let known = |k: &String| matches!(k.as_str(), "min" | "max" | "step");
    if !map.contains_key("min") || !map.contains_key("max") || !map.keys().all(known) {
        return Err(String::from(
            "vary is a mapping, but not of min, max and optionally step",
        ));
    }
    let (min, max) = (bound("min", &map["min"])?, bound("max", &map["max"])?);
    let step = match map.get("step") {
        Some(step) => bound("step", step)?,
        None => Bound {
            number: Decimal {
                negative: false,
                digits: String::from("1"),
                power: 0,
            },
            unit: min.unit.clone(),
            integer: true,
        },
    };
    if min.unit.is_some() != max.unit.is_some() || min.unit.is_some() != step.unit.is_some() {
        return Err(String::from(
            "min, max and step are not each a number or each a text",
        ));
    }
    if min.unit != max.unit || min.unit != step.unit {
        return Err(String::from("min, max and step have different units"));
    }
    let scale = [&min, &max, &step]
        .iter()
        .map(|b| b.number.decimals())
        .max()
        .unwrap_or(0);
    let whole = |name: &str, b: &Bound| {
        b.number
            .scaled(scale)
            .ok_or_else(|| format!("{name} has too many digits to count"))
    };
    let (lo, hi, by) = (
        whole("min", &min)?,
        whole("max", &max)?,
        whole("step", &step)?,
    );
    if by <= 0 {
        return Err(String::from("step is not above 0"));
    }
    if lo > hi {
        return Err(String::from("min is above max"));
    }
    let count = (hi - lo) / by + 1;
    if count > MAX_RANGE as i128 {
        return Err(format!("the range has more than {MAX_RANGE} values"));
    }
    let decimals = min.number.decimals().max(step.number.decimals());
    let integer = scale == 0 && min.integer && max.integer && step.integer;
    Ok((0..count)
        .map(|i| {
            let v = lo + i * by;
            if v == lo {
                return map["min"].clone();
            }
            if v == hi {
                return map["max"].clone();
            }
            let text = decimal_text(v, scale, decimals);
            match &min.unit {
                Some(unit) => Value::from(format!("{text}{unit}")),
                None if integer => i64::try_from(v)
                    .map(Value::from)
                    .or_else(|_| u64::try_from(v).map(Value::from))
                    .unwrap_or_else(|_| Value::from(text.parse::<f64>().unwrap_or(f64::NAN))),
                None => Value::from(text.parse::<f64>().unwrap_or(f64::NAN)),
            }
        })
        .collect())
}

/// A mapping of exactly `value` and `vary` in a document: where it is, and its marker or why it
/// is none.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Found {
    /// `part:<name>`, `link:<id>` or `document`.
    pub subject: String,
    /// The path below the subject, as [`Marker::path`].
    pub path: String,
    /// The JSON pointer of the mapping in the document.
    pub pointer: String,
    pub marker: Result<Marker, String>,
}

/// The pointer of a member of the value at `base`.
fn pointer_to(base: &str, key: &str) -> String {
    format!("{base}/{}", key.replace('~', "~0").replace('/', "~1"))
}

/// The markers of one subject, and every mapping of `value` and `vary` of the document.
struct Walk<'a> {
    subject: String,
    markers: Vec<Marker>,
    found: &'a mut Vec<Found>,
}

impl Walk<'_> {
    /// When `value` is a mapping of exactly `value` and `vary`: lists it, and gives the marked
    /// value of a marker.
    fn place(&mut self, value: &Value, path: &str, pointer: &str) -> Option<Option<Value>> {
        let marking = marking(value)?;
        let marker = marking.map(|m| Marker {
            path: path.to_string(),
            value: m.value,
            vary: m.vary,
        });
        let marked = marker.as_ref().ok().map(|m| m.value.clone());
        if let Ok(m) = &marker {
            self.markers.push(m.clone());
        }
        self.found.push(Found {
            subject: self.subject.clone(),
            path: path.to_string(),
            pointer: pointer.to_string(),
            marker,
        });
        self.inside(value, path, pointer);
        Some(marked)
    }

    /// The mappings of `value` and `vary` inside the `value` and the `vary` of the mark `mark`,
    /// listed as no marker (D432): a search sets a mark's value whole and varies none of them.
    fn inside(&mut self, mark: &Value, path: &str, pointer: &str) {
        for key in ["value", "vary"] {
            let Some(held) = mark.get(key) else { continue };
            let reason = format!(
                "a mark inside a mark's {key} is not searched: a search sets the outer mark's value whole"
            );
            self.pass_over(held, &join(path, key), &pointer_to(pointer, key), &reason);
        }
    }

    /// Lists every mapping of `value` and `vary` in `value`, `value` itself included, as no
    /// marker, for `reason`.
    fn pass_over(&mut self, value: &Value, path: &str, pointer: &str, reason: &str) {
        let mut at = Vec::new();
        marks_in(value, path, pointer, &mut at);
        for (path, pointer) in at {
            self.found.push(Found {
                subject: self.subject.clone(),
                path,
                pointer,
                marker: Err(reason.to_string()),
            });
        }
    }

    /// A link's `from`, `to` or `carries`: a mapping of `value` and `vary` there, or inside it,
    /// is listed as no marker, since the link's id is made of these.
    fn end(&mut self, value: &Value, path: &str, pointer: &str) {
        let reason = format!("a link's {path} is not searched: the link's id is made of it");
        if marking(value).is_some() {
            self.found.push(Found {
                subject: self.subject.clone(),
                path: path.to_string(),
                pointer: pointer.to_string(),
                marker: Err(reason),
            });
            self.inside(value, path, pointer);
        } else {
            self.pass_over(value, path, pointer, &reason);
        }
    }

    /// A part's field `block` when it is one of the block fields: a marked place there, or else
    /// every mapping of `value` and `vary` inside it listed as no marker, since the field names
    /// the part's block.
    fn block(&mut self, value: &Value, path: &str, pointer: &str) {
        if self.place(value, path, pointer).is_none() {
            let reason = format!(
                "a mark inside a part's {path} is not searched: the field names the part's block"
            );
            self.pass_over(value, path, pointer, &reason);
        }
    }

    /// Replaces every marked place in `value` by its value and lists it, with `path` as prefix;
    /// a mapping of `value` and `vary` that is no marker stays as it is.
    fn unmark(&mut self, value: &Value, path: &str, pointer: &str) -> Value {
        match self.place(value, path, pointer) {
            Some(Some(marked)) => return marked,
            Some(None) => return value.clone(),
            None => {}
        }
        match value {
            Value::Object(map) => Value::Object(
                map.iter()
                    .map(|(k, v)| {
                        (
                            k.clone(),
                            self.unmark(v, &join(path, k), &pointer_to(pointer, k)),
                        )
                    })
                    .collect(),
            ),
            Value::Array(items) => Value::Array(
                items
                    .iter()
                    .enumerate()
                    .map(|(i, v)| {
                        let key = i.to_string();
                        self.unmark(v, &join(path, &key), &pointer_to(pointer, &key))
                    })
                    .collect(),
            ),
            other => other.clone(),
        }
    }
}

/// `key` below the path `path`, joined with `.`; `key` alone below the empty path.
fn join(path: &str, key: &str) -> String {
    if path.is_empty() {
        key.to_string()
    } else {
        format!("{path}.{key}")
    }
}

/// The path and the pointer of every mapping of exactly `value` and `vary` in `value` at
/// `path` and `pointer`, `value` itself included, in document order.
fn marks_in(value: &Value, path: &str, pointer: &str, out: &mut Vec<(String, String)>) {
    if marking(value).is_some() {
        out.push((path.to_string(), pointer.to_string()));
    }
    match value {
        Value::Object(map) => {
            for (k, v) in map {
                marks_in(v, &join(path, k), &pointer_to(pointer, k), out);
            }
        }
        Value::Array(items) => {
            for (i, v) in items.iter().enumerate() {
                let key = i.to_string();
                marks_in(v, &join(path, &key), &pointer_to(pointer, &key), out);
            }
        }
        _ => {}
    }
}

/// One scalar as a name: a string as it is, a number or a boolean as its text.
pub(crate) fn name_of(value: Option<&Value>) -> Option<String> {
    match value? {
        Value::String(s) => Some(s.clone()),
        Value::Number(n) => Some(n.to_string()),
        Value::Bool(b) => Some(b.to_string()),
        _ => None,
    }
}

/// The links one entry of a class's `refs` makes from a part with `fields` (its marked places
/// already read as their values), in the order of the field: per text that is not empty, the
/// part it names (the text before the first `split`, the whole text without), the link's name
/// (the sibling key `carries` of the record, or of the part for a field `<name>`) and its fields
/// (the record's keys but `carries`; none for `<name>`). A target that is not empty after the
/// split is kept; a value that is no text, a number or a boolean makes none.
fn referenced(
    r: &Ref,
    fields: &Map<String, Value>,
) -> Vec<(String, Option<String>, Map<String, Value>)> {
    let target = |value: Option<&Value>| {
        let text = name_of(value)?;
        let to = match &r.split {
            Some(split) => text.split(split.as_str()).next().unwrap_or("").to_string(),
            None => text,
        };
        Some(to).filter(|t| !t.is_empty())
    };
    let carries_of =
        |record: &Map<String, Value>| r.carries.as_ref().and_then(|key| name_of(record.get(key)));
    let mut out = Vec::new();
    match r.path() {
        (name, None) => {
            let values: Vec<&Value> = match fields.get(name) {
                Some(Value::Array(items)) => items.iter().collect(),
                Some(one) => vec![one],
                None => Vec::new(),
            };
            for value in values {
                if let Some(to) = target(Some(value)) {
                    out.push((to, carries_of(fields), Map::new()));
                }
            }
        }
        (name, Some(key)) => {
            let Some(Value::Array(items)) = fields.get(name) else {
                return out;
            };
            for item in items {
                let Value::Object(record) = item else {
                    continue;
                };
                let Some(to) = target(record.get(key)) else {
                    continue;
                };
                let rest: Map<String, Value> = record
                    .iter()
                    .filter(|(k, _)| Some(k.as_str()) != r.carries.as_deref())
                    .map(|(k, v)| (k.clone(), v.clone()))
                    .collect();
                out.push((to, carries_of(record), rest));
            }
        }
    }
    out
}

/// The file stem of a path with forward slashes.
pub(crate) fn stem(path: &str) -> String {
    let file = path.rsplit('/').next().unwrap_or(path);
    match file.rsplit_once('.') {
        Some((stem, _)) if !stem.is_empty() => stem.to_string(),
        _ => file.to_string(),
    }
}

/// Reads a `parts-links/1` document of `class` at `path` into a graph. A part's block is the
/// word it writes in `block`; no alias is applied (see [`read_with_aliases`]).
pub fn read(class: &DocumentClass, path: &str, doc: &Value) -> Graph {
    let fields = [String::from(DEFAULT_BLOCK_FIELD)];
    read_with_aliases(class, path, doc, &fields, &BTreeMap::new())
}

/// Reads a `parts-links/1` document of `class` at `path` into a graph. A part's block word is
/// that of the first of `block_fields` (the manifest's `blocks.field`, see
/// [`crate::manifest::Blocks::fields`]) the part has as a text, a number or a boolean; a field
/// that holds a mapping, a list or an empty text is passed over, and a part with none of them
/// has no block. A marked place `{value, vary}` in a listed field is a marker with that field
/// as its path, and its value is that field's word, in listed order: a marked first field wins
/// over a plain second; a marker whose value is no word, and a mapping of `value` and `vary`
/// whose `vary` is in neither form of [`range`], is passed over.
/// A word that `aliases` (the manifest's `blocks.aliases`) names is replaced by the block it
/// stands for. The graph keeps the block, not the word written; a word no alias names stays.
/// The key `block` stays out of a part's fields when it is one of `block_fields`.
pub fn read_with_aliases(
    class: &DocumentClass,
    path: &str,
    doc: &Value,
    block_fields: &[String],
    aliases: &BTreeMap<String, String>,
) -> Graph {
    read_found(class, path, doc, block_fields, aliases).0
}

/// [`read_with_aliases`], with every mapping of exactly `value` and `vary` of the document in
/// document order (parts, then links, then the document's own keys, then every mapping no walk
/// reached, D432): a marker of the graph, or why it is none. A mapping nested in another one is
/// listed too, as none.
pub(crate) fn read_found(
    class: &DocumentClass,
    path: &str,
    doc: &Value,
    block_fields: &[String],
    aliases: &BTreeMap<String, String>,
) -> (Graph, Vec<Found>) {
    let mut found = Vec::new();
    let block_key_listed = block_fields.iter().any(|f| f == DEFAULT_BLOCK_FIELD);
    let name = name_of(doc.get(&class.name)).unwrap_or_else(|| stem(path));
    let border: Vec<String> = match doc.get("border") {
        Some(Value::Array(items)) => items.iter().filter_map(|v| name_of(Some(v))).collect(),
        Some(one) => name_of(Some(one)).into_iter().collect(),
        None => Vec::new(),
    };

    let mut parts = Vec::new();
    if let Some(Value::Object(map)) = doc.get("parts") {
        for (id, raw) in map {
            let mut walk = Walk {
                subject: format!("part:{id}"),
                markers: Vec::new(),
                found: &mut found,
            };
            let base = pointer_to("/parts", id);
            let mut fields = Map::new();
            if let Value::Object(written) = raw {
                for (k, v) in written {
                    let at = pointer_to(&base, k);
                    if block_key_listed && k.as_str() == DEFAULT_BLOCK_FIELD {
                        walk.block(v, k, &at);
                    } else {
                        fields.insert(k.clone(), walk.unmark(v, k, &at));
                    }
                }
            }
            let markers = walk.markers;
            let block = block_fields
                .iter()
                .find_map(|field| {
                    let written = raw.get(field)?;
                    let word = match marked(written) {
                        Some(m) => name_of(Some(&m.value)),
                        None => name_of(Some(written)),
                    };
                    word.filter(|word| !word.is_empty())
                })
                .map(|word| aliases.get(&word).cloned().unwrap_or(word));
            let kind = match fields.get("kind") {
                Some(Value::String(s)) => Some(s.clone()),
                _ => None,
            };
            let by = |field: Option<&String>| field.and_then(|f| name_of(fields.get(f)));
            let contain = class.contain.as_ref();
            let inside = by(contain.and_then(|c| c.inside.as_ref()));
            let per = by(contain.and_then(|c| c.per.as_ref()));
            // An empty text names no document: no nesting (D469 c).
            let nests = by(class.nests.as_ref().map(|n| &n.field)).filter(|d| !d.is_empty());
            parts.push(Part {
                nests,
                on_border: border.iter().any(|b| b == id),
                id: id.clone(),
                block,
                kind,
                fields,
                inside,
                per,
                markers,
            });
        }
    }

    let mut links = Vec::new();
    let mut seen: BTreeMap<String, usize> = BTreeMap::new();
    if let Some(Value::Array(items)) = doc.get("links") {
        for (index, raw) in items.iter().enumerate() {
            let Value::Object(map) = raw else { continue };
            let from = name_of(map.get("from"));
            let to = name_of(map.get("to"));
            let carries = name_of(map.get("carries"));
            let shown = |v: &Option<String>| v.clone().unwrap_or_else(|| String::from("?"));
            let text = format!("{}->{}:{}", shown(&from), shown(&to), shown(&carries));
            let n = seen.entry(text.clone()).or_insert(0);
            *n += 1;
            let id = if *n == 1 { text } else { format!("{text}#{n}") };
            let mut walk = Walk {
                subject: format!("link:{id}"),
                markers: Vec::new(),
                found: &mut found,
            };
            let base = format!("/links/{index}");
            let mut fields = Map::new();
            for (k, v) in map {
                let at = pointer_to(&base, k);
                if matches!(k.as_str(), "from" | "to" | "carries") {
                    walk.end(v, k, &at);
                } else {
                    fields.insert(k.clone(), walk.unmark(v, k, &at));
                }
            }
            let markers = walk.markers;
            links.push(Link {
                id,
                from,
                to,
                carries,
                fields,
                added_by: None,
                markers,
            });
        }
    }
    for part in &parts {
        for r in &class.refs {
            for (to, carries, fields) in referenced(r, &part.fields) {
                let text = format!("{}->{to}:{}", part.id, carries.as_deref().unwrap_or("?"));
                let n = seen.entry(text.clone()).or_insert(0);
                *n += 1;
                links.push(Link {
                    id: if *n == 1 { text } else { format!("{text}#{n}") },
                    from: Some(part.id.clone()),
                    to: Some(to),
                    carries,
                    fields,
                    added_by: Some(r.field.clone()),
                    markers: Vec::new(),
                });
            }
        }
    }

    // One group per containing part and word: a part that holds parts `in` it and parts `per`
    // it has two groups, the `in` group first.
    let mut groups: Vec<Group> = Vec::new();
    for part in &parts {
        for (word, holder) in [("in", &part.inside), ("per", &part.per)] {
            let Some(holder) = holder else { continue };
            if holder == &part.id || !parts.iter().any(|p| &p.id == holder) {
                continue;
            }
            match groups
                .iter_mut()
                .find(|g| &g.id == holder && g.contain == word)
            {
                Some(group) => group.members.push(part.id.clone()),
                None => groups.push(Group {
                    id: holder.clone(),
                    contain: word.to_string(),
                    members: vec![part.id.clone()],
                }),
            }
        }
    }
    let order = |id: &str| parts.iter().position(|p| p.id == id).unwrap_or(usize::MAX);
    groups.sort_by_key(|g| (order(&g.id), g.contain != "in"));

    let mut walk = Walk {
        subject: String::from("document"),
        markers: Vec::new(),
        found: &mut found,
    };
    let mut unread = Vec::new();
    if let Value::Object(map) = doc {
        for (key, value) in map {
            if matches!(key.as_str(), "parts" | "links") {
                continue;
            }
            let pointer = pointer_to("", key);
            let before = walk.markers.len();
            walk.unmark(value, key, &pointer);
            let known = matches!(key.as_str(), "format" | "summary" | "border")
                || *key == class.name
                || class.ignore.contains(key)
                || class.sequences.as_ref().is_some_and(|s| *key == s.at);
            if !known && walk.markers.len() == before {
                unread.push(pointer);
            }
        }
    }
    let markers = walk.markers;

    // The sequences: each entry of the list at `at` that is a mapping, its name a scalar (`?`
    // without), its start a scalar, its steps every entry of the list at `steps` as written (a
    // scalar as its text, anything else as its JSON).
    let mut sequences = Vec::new();
    if let Some(spec) = &class.sequences
        && let Some(Value::Array(entries)) = doc.get(&spec.at)
    {
        for entry in entries {
            let Value::Object(entry) = entry else {
                continue;
            };
            let steps = match entry.get(&spec.steps) {
                Some(Value::Array(items)) => items
                    .iter()
                    .map(|v| name_of(Some(v)).unwrap_or_else(|| v.to_string()))
                    .collect(),
                _ => Vec::new(),
            };
            sequences.push(Sequence {
                name: name_of(entry.get(&spec.name)).unwrap_or_else(|| String::from("?")),
                start: spec.start.as_ref().and_then(|k| name_of(entry.get(k))),
                steps,
            });
        }
    }

    // Every other mapping of exactly `value` and `vary` (the class of D432): a part, a link,
    // `parts`, `links` or the document that is one itself, and one under a `parts` that is no
    // mapping, a part that is no mapping, a `links` that is no list or a link that is no
    // mapping. A search reads none of them; each is listed as no marker, so every mark of the
    // document is a place or passed over with its reason.
    let listed: HashSet<String> = found.iter().map(|f| f.pointer.clone()).collect();
    let mut rest = Vec::new();
    marks_in(doc, "", "", &mut rest);
    for (path, pointer) in rest {
        if !listed.contains(&pointer) {
            found.push(Found {
                subject: String::from("document"),
                path,
                pointer,
                marker: Err(String::from(
                    "not searched: a search varies marks in the fields of parts and links and in the document's own keys",
                )),
            });
        }
    }

    let graph = Graph {
        format: FORMAT.to_string(),
        document: path.to_string(),
        class: class.class.clone(),
        name,
        parts,
        links,
        groups,
        border,
        markers,
        unread,
        sequences,
        nests_field: class.nests.as_ref().map(|n| n.field.clone()),
    };
    (graph, found)
}

/// The parts `part` sits in through `in`, nearest first, read from `parents` (each shown part
/// that sits `in` another shown part, to that part); a chain is cut where it closes.
pub fn in_ancestors<K: Ord + Copy>(parents: &BTreeMap<K, K>, part: K) -> Vec<K> {
    let mut out = Vec::new();
    let mut cur = parents.get(&part).copied();
    while let Some(p) = cur {
        if p == part || out.contains(&p) {
            break;
        }
        out.push(p);
        cur = parents.get(&p).copied();
    }
    out
}

/// The roots `collapse: all` passes through, outermost first: a shown part that sits in no
/// shown part but the roots before it and holds every other shown part that is no root (at any
/// depth through `in`). `collapse: all` collapses no root; it collapses the regions in no
/// region but the roots. A document without a root has none, and collapses as before.
pub fn collapse_roots<K: Ord + Copy>(parents: &BTreeMap<K, K>, shown: &[K]) -> Vec<K> {
    let ancestors: BTreeMap<K, Vec<K>> = shown
        .iter()
        .map(|&k| (k, in_ancestors(parents, k)))
        .collect();
    let mut roots: Vec<K> = Vec::new();
    loop {
        let rest: Vec<K> = shown
            .iter()
            .copied()
            .filter(|k| !roots.contains(k))
            .collect();
        let root = rest.iter().copied().find(|&r| {
            ancestors[&r].iter().all(|a| roots.contains(a))
                && rest.len() > 1
                && rest.iter().all(|&k| k == r || ancestors[&k].contains(&r))
        });
        match root {
            Some(r) => roots.push(r),
            None => return roots,
        }
    }
}
