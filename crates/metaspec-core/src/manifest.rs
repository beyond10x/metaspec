//! The manifest of a pack, format `metaspec-pack/1`.
//!
//! A manifest is metaspec's description of a pack; the pack knows nothing of it. The manifests
//! of public packs are metaspec's `packs/<name>.yaml` (see [`crate::known`]); the manifest of a
//! private pack is given by its path at run time.
//!
//! A manifest is read in two steps: its YAML is validated against the JSON Schema in
//! `schema/metaspec-pack-1.schema.json`, then decoded into [`Manifest`]. The schema is the
//! contract; the types below decode exactly what it allows.

use crate::report::Issue;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};

/// The format name a manifest carries.
pub const FORMAT: &str = "metaspec-pack/1";

/// The schema of the manifest.
pub const SCHEMA: &str = include_str!("../../../schema/metaspec-pack-1.schema.json");

/// The colours of metaspec's palette, the only colour names a pack may write.
pub const PALETTE: &[&str] = &[
    "blue", "violet", "green", "teal", "amber", "orange", "red", "pink", "cyan", "lime", "brown",
    "fuchsia", "slate",
];

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Manifest {
    pub format: String,
    pub pack: String,
    pub title: String,
    #[serde(default)]
    pub summary: Option<String>,
    pub visibility: Visibility,
    #[serde(default)]
    pub source_url: Option<String>,
    /// Where one file of the pack is read on the web, with the placeholder `{path}`.
    #[serde(default)]
    pub source_file_url: Option<String>,
    #[serde(default)]
    pub extends: Option<String>,
    /// The blocks. Only a manifest with `extends` may leave them out: it inherits the base's
    /// (see [`crate::pack::inherit`]).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub blocks: Option<Blocks>,
    #[serde(default)]
    pub kpis: Option<Kpis>,
    /// The ids the pack's tools answer among their KPI values that are no KPI. Such an id enters
    /// no score. Not written when empty.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub counts: Vec<String>,
    #[serde(default)]
    pub documents: Vec<DocumentClass>,
    #[serde(default)]
    pub tool: Option<Tool>,
    #[serde(default)]
    pub presentation: Option<Presentation>,
    /// Links to pages outside the pack, drawn on the pack's index (D327). Not written when
    /// empty.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub links: Vec<crate::links::Link>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Visibility {
    Public,
    Private,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Blocks {
    pub path: String,
    #[serde(default)]
    pub strip_prefix: Option<String>,
    /// The part fields that carry a part's block word, in order: one name or a list in the
    /// manifest. Empty means [`DEFAULT_BLOCK_FIELD`] alone; read it with [`Blocks::fields`].
    #[serde(
        default,
        deserialize_with = "one_or_more",
        skip_serializing_if = "Vec::is_empty"
    )]
    pub field: Vec<String>,
    /// A part's block word mapped to the block of the pack it stands for. Every target is a
    /// block of the pack and no word is one; the pack's loader refuses the manifest otherwise.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub aliases: BTreeMap<String, String>,
    /// Where the pack's contracts live: each YAML file under the directory is a block of the
    /// pack named after its stem (see [`crate::pack::Pack::contracts`]).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub contracts: Option<Contracts>,
}

/// `blocks.contracts`: a directory of the pack whose YAML files are its contracts, the globs of
/// contract files that lie elsewhere in the pack, and the layer their blocks are drawn in.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Contracts {
    pub path: String,
    /// Globs relative to the pack: every `.yaml` or `.yml` file one matches is a contract too,
    /// named after its stem without `strip`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub also: Vec<String>,
    /// The end taken off the stem of a file `also` matches, when the stem ends with it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub strip: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub layer: Option<ContractLayer>,
}

/// The layer of every contract block, as a layer directory of the blocks names one.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ContractLayer {
    pub number: u32,
    pub name: String,
}

/// The part field that carries the block word when the manifest's `blocks.field` names none.
pub const DEFAULT_BLOCK_FIELD: &str = "block";

impl Blocks {
    /// The part fields that carry a part's block word, in order: `blocks.field`, or
    /// [`DEFAULT_BLOCK_FIELD`] alone when it names none. A part's word is that of the first
    /// listed field it has as one non-empty text, a number or a boolean.
    pub fn fields(&self) -> Vec<String> {
        if self.field.is_empty() {
            vec![String::from(DEFAULT_BLOCK_FIELD)]
        } else {
            self.field.clone()
        }
    }
}

/// One text or a list of texts, as a list.
fn one_or_more<'de, D: serde::Deserializer<'de>>(d: D) -> Result<Vec<String>, D::Error> {
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum OneOrMore {
        One(String),
        More(Vec<String>),
    }
    Ok(match OneOrMore::deserialize(d)? {
        OneOrMore::One(one) => vec![one],
        OneOrMore::More(more) => more,
    })
}

/// A list of texts written as the one text when it holds one, else as the list: the inverse of
/// [`one_or_more`].
fn one_or_list<S: serde::Serializer>(list: &[String], s: S) -> Result<S::Ok, S::Error> {
    match list {
        [one] => s.serialize_str(one),
        more => more.serialize(s),
    }
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Kpis {
    /// The catalogues, in order: one path or a list in the manifest, written back the same way.
    /// The rows of every catalogue are the pack's KPIs.
    #[serde(deserialize_with = "one_or_more", serialize_with = "one_or_list")]
    pub path: Vec<String>,
    #[serde(default)]
    pub fields: KpiFields,
    /// The pack's words of a catalogue row's `direction`. None: metaspec's own words (see
    /// [`KpiDirections::default`]); read them with [`Kpis::direction_words`].
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub directions: Option<KpiDirections>,
}

impl Kpis {
    /// The words of a catalogue row's `direction`: `directions`, or metaspec's own.
    pub fn direction_words(&self) -> KpiDirections {
        self.directions.clone().unwrap_or_default()
    }

    /// The first catalogue: the one a page names as its source.
    pub fn first(&self) -> &str {
        self.path.first().map(String::as_str).unwrap_or_default()
    }
}

/// The word of metaspec's catalogue for a value that is better when higher.
pub const HIGHER_IS_BETTER: &str = "higher_is_better";

/// The word of metaspec's catalogue for a value that is better when lower.
pub const LOWER_IS_BETTER: &str = "lower_is_better";

/// `kpis.directions`: the words of a catalogue row's `direction` for a value that is better when
/// higher and when lower. A word in neither list is no direction; a word in both refuses the
/// manifest.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct KpiDirections {
    pub higher: Vec<String>,
    pub lower: Vec<String>,
}

impl Default for KpiDirections {
    /// The words of metaspec's catalogue: [`HIGHER_IS_BETTER`] and [`LOWER_IS_BETTER`].
    fn default() -> Self {
        KpiDirections {
            higher: vec![String::from(HIGHER_IS_BETTER)],
            lower: vec![String::from(LOWER_IS_BETTER)],
        }
    }
}

/// The pack's names of the neutral KPI fields.
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct KpiFields {
    #[serde(default = "default_measure")]
    pub measure: String,
    #[serde(default = "default_modes")]
    pub modes: String,
}

fn default_measure() -> String {
    String::from("measure")
}

fn default_modes() -> String {
    String::from("modes")
}

impl Default for KpiFields {
    fn default() -> Self {
        KpiFields {
            measure: default_measure(),
            modes: default_modes(),
        }
    }
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct DocumentClass {
    pub class: String,
    pub title: String,
    pub paths: Vec<String>,
    /// Globs of files that `paths` match and that are no documents of the class: such a file
    /// is not read. Each glob is matched against the whole path relative to the pack.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub exclude: Vec<String>,
    /// The values of a document's top-level `format` that belong to the class (D285): a file
    /// `paths` match whose `format` is another value is left out as `exclude` leaves it out; a
    /// file without `format`, or whose `format` is no text (D301), is kept. Empty: every file is
    /// read.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub formats: Vec<String>,
    pub shape: Shape,
    pub name: String,
    #[serde(default)]
    pub contain: Option<Contain>,
    #[serde(default)]
    pub views: Vec<View>,
    /// For `records/1` the tables of a document's page; for `parts-links/1` the tables of a
    /// part's focus page, `at` naming a part field that holds a list of records.
    #[serde(default)]
    pub tables: Vec<Table>,
    /// For a `parts-links/1` class: the part fields that name parts, each value a link the reader
    /// adds (see [`Ref`]).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub refs: Vec<Ref>,
    /// For a `parts-links/1` class: the part field that names, by its digest, a document the
    /// part nests (see [`Nests`]).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub nests: Option<Nests>,
    /// The focus pages of a `parts-links/1` class: none writes one per part (see
    /// [`DocumentClass::focus_min_links`]).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub focus: Option<Focus>,
    /// Top-level keys of a `parts-links/1` document that metaspec leaves unread on purpose: no
    /// finding `unread_key` names them (see [`crate::graph::Graph::unread`]).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub ignore: Vec<String>,
    /// For a `parts-links/1` class: where a document lists its sequences, each an ordered path
    /// of link references (see [`crate::graph::Sequence`]). The key `at` is read, so it is no
    /// `unread_key`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sequences: Option<Sequences>,
    /// Links to pages outside the pack, drawn on each document page of the class and beside the
    /// document in the index; `{document}` and `{path}` are put in (D327, D330). Not written
    /// when empty.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub links: Vec<crate::links::Link>,
    /// What the pack's own check is meant to say of the documents of the class: `invalid` for
    /// broken examples, each meant to fail a rule. `metaspec pack check` counts them as
    /// `counts.broken_documents`. Absent: no expectation.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expect: Option<Expect>,
    /// The fields whose text describes a part or a link of the class, in order: the first a part
    /// or link holds as a text that is not blank is its description (`metadata.parts`,
    /// `metadata.links`). Absent: [`DEFAULT_DESCRIBE`]; read it with
    /// [`DocumentClass::describe_fields`].
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub describe: Option<Vec<String>>,
}

/// The fields that describe a part or a link of a class without `describe`.
pub const DEFAULT_DESCRIBE: [&str; 2] = ["summary", "description"];

/// The expectation of a document class ([`DocumentClass::expect`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Expect {
    /// Every document of the class is meant to fail a rule of the pack's check.
    Invalid,
}

/// `sequences` of a `parts-links/1` class: the top-level key `at` of a document holds a list of
/// entries; each entry's key `name` holds the sequence's name, `start` where it starts (a part
/// id, optional), `steps` a list of link references in the order of the path. Each value is a
/// key, not a pointer.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Sequences {
    pub at: String,
    pub name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub start: Option<String>,
    pub steps: String,
    /// How a finding binds to a sequence; none binds no finding.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub findings: Option<SequenceFindings>,
}

/// `sequences.findings`: the names of finding fields (a finding list's `fields`). A finding
/// belongs to the sequence whose name equals its field `by`, is about the part its field `part`
/// names there, and carries the text of its field `reason`. Each name is mapped by a finding
/// list of the check, or the manifest is refused.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct SequenceFindings {
    pub by: String,
    pub part: String,
    pub reason: String,
}

impl DocumentClass {
    /// The fields that describe a part or a link: `describe`, or [`DEFAULT_DESCRIBE`].
    pub fn describe_fields(&self) -> Vec<String> {
        match &self.describe {
            Some(fields) => fields.clone(),
            None => DEFAULT_DESCRIBE.iter().map(|f| f.to_string()).collect(),
        }
    }

    /// The fewest links of the document a part is an end of for its focus page; none when the
    /// class writes no focus page (`focus: false`). Without `focus`, and with `focus: true`,
    /// every part has one (0).
    pub fn focus_min_links(&self) -> Option<usize> {
        match &self.focus {
            None | Some(Focus::On(true)) => Some(0),
            Some(Focus::On(false)) => None,
            Some(Focus::Limit(limit)) => Some(limit.min_links.unwrap_or(0)),
        }
    }

    /// How the focus pages of the class draw in the layout `sides`; none draws them in the
    /// layout of the document's first view that is neither lanes nor cards (D248).
    pub fn focus_sides(&self) -> Option<&FocusSides> {
        match &self.focus {
            Some(Focus::Limit(limit)) => limit.sides.as_ref(),
            _ => None,
        }
    }

    /// The view whose `wrap_width` bounds the focus pages in the layout `sides` (D317): the
    /// class's first view that is neither lanes nor cards (D248), when the class has `sides`.
    /// `metaspec pack check` does not name its `wrap_width` as ignored (D324).
    pub fn sides_bound_view(&self) -> Option<&View> {
        self.focus_sides()?;
        self.views.iter().find(|v| v.layout.draws_focus())
    }

    /// Whether a focus page of the class writes `table`, of `rows` rows, inside a closed
    /// `<details>` (D262): when `fold` names it and it has rows; a table without rows is written
    /// as without `fold` (D293). One rule for the static page and the docs site.
    pub fn focus_folds(&self, table: FocusTable, rows: usize) -> bool {
        match &self.focus {
            Some(Focus::Limit(limit)) => rows > 0 && limit.fold.contains(&table),
            _ => false,
        }
    }
}

/// One entry of `refs`: a part field whose values name parts. `field` is `<name>` (the field
/// holds a text, or a list of texts) or `<name>[].<key>` (the field holds a list of records, and
/// the key of each record a text); the schema refuses any other form. Each text makes a link from
/// the part that holds it to the part it names, the text before the first `split` (the whole
/// text without); `carries` names the sibling key whose value is the link's name.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Ref {
    pub field: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub carries: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub split: Option<String>,
}

impl Ref {
    /// The part field and, for `<name>[].<key>`, the key of each record.
    pub fn path(&self) -> (&str, Option<&str>) {
        match self.field.split_once("[].") {
            Some((name, key)) => (name, Some(key)),
            None => (self.field.as_str(), None),
        }
    }
}

/// `nests` of a `parts-links/1` class: the part field `field` holds, as a text, the digest of a
/// document the part nests, `sha256:` and the SHA-256 of the document's bytes (D460). The part
/// is drawn with the nested document inside its box.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Nests {
    pub field: String,
}

/// `focus` of a document class: `true` or `false`, or `{ min_links?: <n>, sides?: {...},
/// fold?: [...] }` with one key or more, n 1 or more.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(untagged)]
pub enum Focus {
    On(bool),
    Limit(FocusLimit),
}

/// `focus: { min_links?: <n>, sides?: {...} }`: a focus page for each part that is an end of n
/// links or more (every part without `min_links`), drawn in the layout `sides` with `sides`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct FocusLimit {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub min_links: Option<usize>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sides: Option<FocusSides>,
    /// The tables of each focus page written inside a closed `<details>` (D262); none folds
    /// none, and the pages are as before.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub fold: Vec<FocusTable>,
}

/// A table of a focus page that `focus.fold` may name (D262): the table of parts or of links.
/// The schema refuses any other name (D263).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum FocusTable {
    Parts,
    Links,
}

/// `focus.sides`: a focus page draws its part's callers left, the part as a card in the middle
/// and its callees right (D223 to D228). Each name is a field, read from the parts or links;
/// none is a word of metaspec. The schema holds at least one key, `by` beside `order`, a
/// non-empty `label` and `card`, and `group_over` 1 or more.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct FocusSides {
    /// The part field each side is split into sections by: one per value, `other` for a part
    /// without a scalar in it. None draws each side as one section.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub by: Option<String>,
    /// The values of `by` whose sections come first, in this order; the other values follow in
    /// the order of the document.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub order: Vec<String>,
    /// The link fields an edge is labelled by, the first that holds a scalar; else the link's
    /// name.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub label: Vec<String>,
    /// The part fields the middle card shows, `name: value`, in this order.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub card: Vec<String>,
    /// A side of more parts than this draws the parts that share their `in` holder as one box.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub group_over: Option<usize>,
}

impl FocusSides {
    /// `group_over` when the manifest names none.
    pub const GROUP_OVER: usize = 8;

    /// The most parts a side draws without grouping.
    pub fn group_over(&self) -> usize {
        self.group_over.unwrap_or(Self::GROUP_OVER)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
pub enum Shape {
    #[serde(rename = "parts-links/1")]
    PartsLinks,
    #[serde(rename = "records/1")]
    Records,
}

impl Shape {
    pub fn as_str(self) -> &'static str {
        match self {
            Shape::PartsLinks => "parts-links/1",
            Shape::Records => "records/1",
        }
    }
}

/// How one part of a document contains another: `{ in: <field> }`, `{ per: <field> }` or both.
/// Each value is the name of the part's field that names the containing part; the schema holds
/// that at least one is given.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Contain {
    /// The part sits inside the part the field names.
    #[serde(rename = "in", default, skip_serializing_if = "Option::is_none")]
    pub inside: Option<String>,
    /// The part exists once per instance of the part the field names.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub per: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct View {
    pub id: String,
    pub title: String,
    pub layout: Layout,
    #[serde(default)]
    pub rows: RowsBy,
    #[serde(default)]
    pub blocks: Vec<String>,
    /// The link names the view shows, each exact or, ending in `*`, a prefix (see
    /// [`carries_selects`]); empty shows every link.
    #[serde(default)]
    pub carries: Vec<String>,
    /// The parts the view shows by a field they write: each field holds one of its values (see
    /// [`where_selects`]); empty selects every part.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub r#where: BTreeMap<String, Vec<String>>,
    /// The parts the view draws apart, each link to them a badge on its caller.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hubs: Option<Hubs>,
    /// The regions the view draws collapsed, each one box with a view of its own parts.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub collapse: Option<Collapse>,
    /// For layout `rows`: a band of more boxes is drawn in rows of at most this many boxes, 2 or
    /// more (the schema holds the bound). `nested` ignores it; `matrix` too.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub wrap: Option<usize>,
    /// For layouts `rows`, `cards` and `lanes`: a band (a lane) is cut into rows by the width of
    /// its boxes, in their order, each row at most this many px wide; a box wider than that
    /// stands alone in its row. With `wrap` the earlier cut wins. `nested` and `matrix` ignore
    /// it (`view_wrap_width_ignored`), except on the view whose bound the focus pages in `sides`
    /// keep to ([`DocumentClass::sides_bound_view`], D317, D324).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub wrap_width: Option<u32>,
    /// For layout `rows`: the words of the bands drawn first, in this order, one or more, each
    /// once (the schema holds both); the other bands follow in the order of their layers. A
    /// band's word is its title without the number: a layer or family name, or a fixed word
    /// ([`BAND_WORDS`]). The other layouts ignore it (`view_order_ignored`).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub order: Vec<String>,
    /// For layout `rows`: how an edge is drawn. `layered` (the default) routes it through a
    /// label in a row of labels and a gap in every row it crosses; `direct` draws it as one curve
    /// between two ports, without label rows or gaps. The other layouts ignore it
    /// (`view_route_ignored`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub route: Option<Route>,
    /// For layout `matrix`: the parts drawn as its columns. None takes the parts with at least
    /// [`MATRIX_IN_DEGREE`] incoming links shown.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub targets: Option<Targets>,
    /// For layout `matrix`: what a cell holds besides the link names. `count`: the number of
    /// links of every cell, a shade by it, the links inside each collapsed region or group in
    /// its diagonal cell and the matrix's total. None keeps the names alone.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cells: Option<Cells>,
    /// For layout `cards`: the part field a region's card shows and the blocks of the entries.
    /// On another layout `metaspec pack check` warns `view_cards_not_cards`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cards: Option<Cards>,
}

/// The words of the bands of layout `rows` that are no layer or family name: the hubs, the
/// names no part has, the parts of a block in no layer, of no block and of a block the pack
/// does not have. A view's `order` may name them beside its pack's layer and family names.
pub const BAND_WORDS: [&str; 5] = [
    "hubs",
    "names no part has",
    "no layer",
    "no block",
    "block the pack does not have",
];

/// `cells` of a view of layout `matrix`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Cells {
    /// Every cell counts the links it stands for.
    Count,
}

/// `cards` of a view of layout `cards`: `summary`, the part field whose text a region's card
/// shows, and `entries`, the blocks whose parts outside regions are the entries, the first band;
/// a region a link from an entry reaches is in the second.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Cards {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub summary: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub entries: Vec<String>,
}

/// The `in_degree` of the targets of a view of layout `matrix` without `targets`.
pub const MATRIX_IN_DEGREE: usize = 3;

/// The targets of a view of layout `matrix`, its columns: the shown parts with at least
/// `in_degree` incoming links shown, and the parts `parts` names. The schema holds that at least
/// one is given.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Targets {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub in_degree: Option<usize>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub parts: Vec<String>,
}

/// The regions a view draws collapsed. A region is a shown part that a shown part sits `in`.
/// `[<part id>]` names regions, `all` collapses every region that sits in no shown region but a
/// root ([`crate::graph::collapse_roots`]: a part that holds every other shown part is not
/// collapsed), and `{ blocks: [<block>] }` every region whose block (after `blocks.aliases`)
/// is listed. A region inside a collapsed region is inside its box. The object form may also
/// hold `groups` (see [`CollapseBlocks`]): the parts of a block in no region, one box per group.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(untagged)]
pub enum Collapse {
    /// `all`.
    Every(Every),
    /// The ids of the regions, one or more.
    Parts(Vec<String>),
    /// The blocks whose regions collapse, and the groups.
    Blocks(CollapseBlocks),
}

/// The id of a part that `collapse` never collapses: the view of the region would take the id
/// of the view `<id>/edges` of a view with hubs. `metaspec pack check` names such a region
/// (`view_region_edges`).
pub const REGION_EDGES: &str = "edges";

/// The word `all` of `collapse`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Every {
    All,
}

/// `collapse: { blocks: [<block>], groups: [...] }`, one of the two keys or both.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct CollapseBlocks {
    /// The blocks whose regions collapse.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub blocks: Vec<String>,
    /// The groups: the shown parts of a block in no region, one box per block or per value of
    /// a part field.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub groups: Vec<CollapseGroup>,
}

/// One entry of `collapse: { groups: [...] }`: the parts of `block` in no region, one box per
/// value of the part field `by`, or one box without `by`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct CollapseGroup {
    pub block: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub by: Option<String>,
}

/// The hubs of a view: the parts with at least `in_degree` incoming links shown in the view,
/// the parts `parts` names and the parts of the blocks `blocks` names. The schema holds that at
/// least one is given.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Hubs {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub in_degree: Option<usize>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub parts: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub blocks: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Layout {
    Rows,
    Nested,
    /// The targets as columns, the parts that link to them as rows, the link names in the cells.
    Matrix,
    /// One band per sequence of the document, its path left to right.
    Lanes,
    /// One card per region, group and other part, in bands by reach from the entries; no edge.
    Cards,
}

impl Layout {
    pub fn as_str(self) -> &'static str {
        match self {
            Layout::Rows => "rows",
            Layout::Nested => "nested",
            Layout::Matrix => "matrix",
            Layout::Lanes => "lanes",
            Layout::Cards => "cards",
        }
    }

    /// Whether a focus page may draw in a view of this layout: not lanes (it draws paths, not a
    /// neighbourhood) and not cards (it draws no link). A focus page draws in the document's
    /// first view whose layout may (D248).
    pub fn draws_focus(self) -> bool {
        !matches!(self, Layout::Lanes | Layout::Cards)
    }

    /// [`Layout::draws_focus`] for a layout by its name, as a scene writes it; a name no layout
    /// has draws none.
    pub fn draws_focus_named(name: &str) -> bool {
        [
            Layout::Rows,
            Layout::Nested,
            Layout::Matrix,
            Layout::Lanes,
            Layout::Cards,
        ]
        .into_iter()
        .any(|l| l.as_str() == name && l.draws_focus())
    }
}

/// How the layout `rows` draws an edge (`route` of a view).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Route {
    /// Through a label in a row of labels and a narrow gap in every row of boxes it crosses.
    #[default]
    Layered,
    /// One curve from a port of one box to a port of the other, its weight the links it stands
    /// for; no label row and no gap.
    Direct,
}

impl Route {
    pub fn as_str(self) -> &'static str {
        match self {
            Route::Layered => "layered",
            Route::Direct => "direct",
        }
    }
}

/// What a row of the layout `rows` is.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum RowsBy {
    /// The layer of the part's block.
    #[default]
    Layer,
    /// The family of the part's block; a block in no family keeps the row of its layer.
    Family,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Table {
    pub title: String,
    pub at: String,
    #[serde(default)]
    pub key: Option<String>,
    pub columns: Vec<String>,
}

/// The pack's own tool and, per verb metaspec offers, the adapter that runs it and maps its
/// answer. The tool knows nothing of metaspec; the adapter is metaspec's.
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Tool {
    /// The argv prefix of the tool. A first element with a slash is a path inside the pack.
    pub run: Vec<String>,
    #[serde(default)]
    pub verbs: Verbs,
    /// Not written in a manifest: the canonical directory of the base pack a tool inherited
    /// through `extends` is read in and runs in, set by [`crate::pack::inherit`]. It is part of
    /// the tool's digest, so the trust of an inherited tool covers that directory.
    #[serde(skip_deserializing, default, skip_serializing_if = "Option::is_none")]
    pub base_dir: Option<String>,
}

/// The verbs a pack's tool is used for, each with its adapter.
#[derive(Debug, Clone, Default, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Verbs {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub check: Option<CheckAdapter>,
    /// The schema holds that a manifest with `simulate` has `check`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub simulate: Option<SimulateAdapter>,
    /// The schema holds that a manifest with `compare` has `simulate`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub compare: Option<CompareAdapter>,
}

impl Verbs {
    /// The names of the declared verbs.
    pub fn names(&self) -> Vec<&'static str> {
        let mut names = Vec::new();
        if self.check.is_some() {
            names.push("check");
        }
        if self.simulate.is_some() {
            names.push("simulate");
        }
        if self.compare.is_some() {
            names.push("compare");
        }
        names
    }
}

/// How metaspec runs the tool to simulate one document and reads the KPI values of its answer.
///
/// metaspec runs `<tool.run> <args> <document>` in the pack directory and reads stdout as JSON,
/// as for [`CheckAdapter`]; `at` and `valid` read the answer the same way. The exit code decides
/// first: an exit outside `exit` fails the run, and only with an exit in it does a text at
/// `error` refuse the document.
#[derive(Debug, Clone, Default, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct SimulateAdapter {
    /// The arguments after `tool.run`; the document's path is appended.
    #[serde(default)]
    pub args: Vec<String>,
    /// The exit codes that come with an answer. Default: 0.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub exit: Option<Vec<i32>>,
    /// A JSON pointer to the document's result in the answer. Default: the whole answer.
    #[serde(default)]
    pub at: String,
    /// A JSON pointer to a text: with an exit in `exit` it refuses the document with that text;
    /// with any other exit the run failed and the text is its message.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
    /// Whether the simulation took the document; false refuses the run. Default: taken.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub valid: Option<Test>,
    /// The KPI values of the document as simulated.
    pub kpis: KpiMap,
    /// The KPI values per part: a mapping from a part name to a mapping like `kpis`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub per_part: Option<KpiMap>,
    /// The KPI values per subject of an axis: by an axis, a word of the manifest, a mapping from
    /// a subject's name to a mapping like `kpis`. An answer without the mapping gives no value.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub subjects: BTreeMap<String, KpiMap>,
    /// How the tool simulates many documents in one run; a search uses it when declared.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub batch: Option<Batch>,
}

/// The largest `limit` of a [`Batch`]: past the length of a command line a whole batch fails.
pub const BATCH_LIMIT_MAX: u64 = 1000;

/// How metaspec runs the tool of a verb on many documents in one run (a search only): it runs
/// `<tool.run> <args> <path-1> ... <path-n>` with 1 to `limit` document paths, and the answer
/// holds at `at` a list of exactly one entry per path, in their order. Every other pointer of
/// the verb's adapter is then relative to one entry, as it is relative to the result at the
/// adapter's own `at` for one document; that `at` and `args` are not used. An exit code outside
/// the adapter's `exit`, no list at `at` or a list of another length fails the whole run; an
/// entry with a text at the adapter's `error` refuses that document alone.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Batch {
    /// The arguments after `tool.run`; the documents' paths are appended.
    #[serde(default)]
    pub args: Vec<String>,
    /// The most documents of one run, at least 2 and at most [`BATCH_LIMIT_MAX`].
    pub limit: u64,
    /// A JSON pointer to the list of results in the answer. Default: the whole answer.
    #[serde(default)]
    pub at: String,
}

impl SimulateAdapter {
    /// The exit codes that come with an answer.
    pub fn exit_codes(&self) -> Vec<i32> {
        self.exit.clone().unwrap_or_else(|| vec![0])
    }
}

/// A mapping from a KPI id to its value in an answer: the mapping at `at`, each entry a number,
/// or an object with the number at `value`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct KpiMap {
    /// A JSON pointer to the mapping, relative to the result.
    pub at: String,
    /// A JSON pointer to the number inside an object entry; a number entry is read as it is.
    #[serde(default)]
    pub value: String,
}

/// The placeholder of a [`CompareAdapter`]'s arguments that stands for the reference, the path
/// `--reference` names inside the pack.
pub const REFERENCE_PLACEHOLDER: &str = "{reference}";

/// The placeholder of a [`CompareAdapter`]'s arguments that stands for a file holding the answer
/// of the document's simulation, written by metaspec in a scratch directory of its own.
pub const SIMULATED_PLACEHOLDER: &str = "{simulated}";

/// How metaspec runs the tool to compare the simulation of one document with a reference (a
/// measured file inside the pack) and reads the distance of each figure from its answer.
///
/// metaspec runs `<tool.run> <args>` in the pack directory, the arguments complete: no document
/// is appended, and each [`REFERENCE_PLACEHOLDER`] and [`SIMULATED_PLACEHOLDER`] in an argument
/// is replaced. It reads stdout as JSON. An exit outside `exit` fails the run. The answer holds
/// per group a mapping from a KPI id to an entry (or, with `per_subject`, from a subject to such
/// a mapping); every other pointer is relative to one entry. An entry with a number at
/// `difference` is comparable and needs numbers at `measured` and `simulated`; one without is
/// not comparable, with the text at `reason`. The verdict is the tool's text at `verdict`:
/// metaspec has no tolerance of its own.
#[derive(Debug, Clone, Default, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct CompareAdapter {
    /// The arguments after `tool.run`, complete, with the placeholders.
    #[serde(default)]
    pub args: Vec<String>,
    /// The exit codes that come with an answer. Default: 0.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub exit: Option<Vec<i32>>,
    /// The groups of figures in the answer, by a word of the manifest.
    pub groups: BTreeMap<String, CompareGroup>,
    /// A JSON pointer to the tool's verdict text inside an entry.
    pub verdict: String,
    /// A JSON pointer to the number simulated less measured inside an entry.
    pub difference: String,
    /// A JSON pointer to the measured number inside an entry.
    pub measured: String,
    /// A JSON pointer to the simulated number inside an entry.
    pub simulated: String,
    /// A JSON pointer to the unit text inside an entry.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unit: Option<String>,
    /// A JSON pointer to the text that says why an entry is not comparable.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
}

impl CompareAdapter {
    /// The exit codes that come with an answer.
    pub fn exit_codes(&self) -> Vec<i32> {
        self.exit.clone().unwrap_or_else(|| vec![0])
    }
}

/// One group of figures in the answer of a compare.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct CompareGroup {
    /// A JSON pointer to the group's mapping in the answer.
    pub at: String,
    /// Whether the mapping is by subject first, then by KPI id; else by KPI id.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub per_subject: bool,
    /// The verdict of an entry of the group that has no text at the adapter's `verdict`: a word
    /// of the manifest for figures the tool lists apart, without a verdict of their own. Without
    /// it such an entry fails the run.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub verdict: Option<String>,
}

/// How metaspec runs the tool to check one document and reads its answer.
///
/// metaspec runs `<tool.run> <args> <document>` in the pack directory and reads stdout as JSON.
/// `at` points at the document's result in that answer; every other pointer is relative to it.
#[derive(Debug, Clone, Default, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct CheckAdapter {
    /// The arguments after `tool.run`; the document's path is appended.
    #[serde(default)]
    pub args: Vec<String>,
    /// The exit codes that come with an answer. Default: 0.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub exit: Option<Vec<i32>>,
    /// A JSON pointer to the document's result in the answer. Default: the whole answer.
    #[serde(default)]
    pub at: String,
    /// A JSON pointer to a text that, when the result has it, refuses the run with that text.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
    /// Whether the document is valid. Default: valid when no finding is gated.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub valid: Option<Test>,
    /// A JSON pointer to the findings per rule, a mapping from a rule to a count.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub counts: Option<String>,
    /// A JSON pointer to KPI values of the document, a mapping from a KPI id to a number.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kpis: Option<String>,
    /// The lists of findings in the result, in the order the findings are shown.
    #[serde(default)]
    pub findings: Vec<FindingList>,
    /// The rules the tool did not run on the document: each becomes a finding that does not
    /// gate, about the document, after the findings of `findings`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub not_run: Option<NotRun>,
    /// Per document class, the arguments its documents are checked with in place of `args`,
    /// and where their result is in place of `at`. Every key is a class of the manifest that
    /// declares the tool.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub classes: BTreeMap<String, ClassCheck>,
    /// How the tool checks many documents in one run; a search uses it when declared.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub batch: Option<Batch>,
    /// Top-level members of the result that metaspec leaves unread on purpose. Any other member
    /// outside the first segment of the adapter's pointers (`valid`, `error`, `counts`, `kpis`,
    /// `findings[].at`, `not_run.at`, `not_run.outcome.at`) is a finding `unread_member` that
    /// does not gate.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub ignore: Vec<String>,
    /// Set by [`CheckAdapter::for_class`] when the class has an entry in `classes`: the answer
    /// is then about the document the entry's arguments name, so no member of it is an
    /// `unread_member` of the document checked. Not part of the manifest, nor of the trust
    /// digest.
    #[serde(skip)]
    pub classed: bool,
}

impl CheckAdapter {
    /// The exit codes that come with an answer.
    pub fn exit_codes(&self) -> Vec<i32> {
        self.exit.clone().unwrap_or_else(|| vec![0])
    }

    /// The adapter a document of the class `class` is checked with: this one, with `args` and
    /// `at` of its entry in `classes` when it has one (an entry without `at` keeps `at`), and
    /// then `classed`.
    pub fn for_class(&self, class: &str) -> CheckAdapter {
        let mut adapter = self.clone();
        if let Some(entry) = self.classes.get(class) {
            adapter.classed = true;
            adapter.args = entry.args.clone();
            if let Some(at) = &entry.at {
                adapter.at = at.clone();
            }
        }
        adapter
    }
}

/// The message of a finding of a rule the tool did not run, when the manifest names none.
pub const NOT_RUN_MESSAGE: &str = "The tool did not run this rule on the document.";

/// `not_run` of the check adapter: a list of rule ids in the result that the tool did not run,
/// and the message of their findings (default [`NOT_RUN_MESSAGE`]).
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct NotRun {
    /// A JSON pointer to the list, relative to the result; a list the answer leaves out, or
    /// null, is empty.
    pub at: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
    /// The outcome of every rule not run (D612): always one, or read at a pointer in the
    /// result. Absent: none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub outcome: Option<OutcomeMap>,
}

/// One entry of `classes` of the check adapter: the arguments after `tool.run` for a document
/// of that class (the document's path is appended), and where its result is in the answer, a
/// JSON pointer in place of the adapter's `at` (none keeps it). Every other pointer of the
/// adapter reads that result. A search checks no document of such a class in a batch.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ClassCheck {
    pub args: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub at: Option<String>,
}

/// A truth read from the answer: the boolean at `at`, or whether the value at `at` equals
/// `equals`.
#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Test {
    pub at: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub equals: Option<Value>,
}

/// Whether a finding is gated: always, never, or as a test of the finding says.
#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
#[serde(untagged)]
pub enum Gate {
    Always(bool),
    When(Test),
}

/// One list of findings in the answer and how one entry maps to a finding. `rule` and
/// `message` are templates: `{<JSON pointer>}` stands for the text at that pointer in the entry.
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct FindingList {
    /// A JSON pointer to the list; a list the answer leaves out is empty.
    pub at: String,
    pub rule: String,
    pub gate: Gate,
    pub message: String,
    pub subject: SubjectMap,
    /// Named texts the finding keeps: per name a JSON pointer in the entry. A pointer the entry
    /// lacks, or one at no text, number or boolean, leaves the field out.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub fields: BTreeMap<String, String>,
    /// The outcome of each entry's finding (D611): always one, or read at a pointer in the
    /// entry. Absent: none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub outcome: Option<OutcomeMap>,
}

/// How an adapter reads the outcome of a finding (D611, D612): always the one written, or the
/// text at `at` looked up in `map`. A text, number or boolean there is looked up as written out;
/// a value `map` does not name, or none, is no outcome.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(untagged)]
pub enum OutcomeMap {
    Always(crate::tool::Outcome),
    Read(OutcomeRead),
}

/// The outcome read at a pointer: `at`, and per text there its outcome.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct OutcomeRead {
    pub at: String,
    pub map: BTreeMap<String, crate::tool::Outcome>,
}

impl OutcomeMap {
    /// The outcome of `value`: an entry of a finding list, or the result for `not_run`.
    pub fn of(&self, value: &Value) -> Option<crate::tool::Outcome> {
        match self {
            OutcomeMap::Always(outcome) => Some(*outcome),
            OutcomeMap::Read(read) => {
                let text = match value.pointer(&read.at)? {
                    Value::String(s) => s.clone(),
                    Value::Number(n) => n.to_string(),
                    Value::Bool(b) => b.to_string(),
                    _ => return None,
                };
                read.map.get(&text).copied()
            }
        }
    }

    /// The pointer it reads, when it reads one.
    pub fn at(&self) -> Option<&str> {
        match self {
            OutcomeMap::Always(_) => None,
            OutcomeMap::Read(read) => Some(read.at.as_str()),
        }
    }
}

/// What a finding is about: always the document, or a rule over the entry.
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(untagged)]
pub enum SubjectMap {
    /// Always `document` (the schema allows no other text).
    Document(String),
    Rule(SubjectRule),
}

/// The subject of a finding: an id, and whether it names a part or a link.
///
/// With `link_when_contains`, an id that contains that text is a link and any other a part.
/// With `kind`, the template's value is looked up in `kinds`; a value not listed means the
/// document. With neither, the id is a part.
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct SubjectRule {
    pub id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub link_when_contains: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kind: Option<String>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub kinds: BTreeMap<String, SubjectKind>,
    /// What an id the drawn graph does not have is about. Default: `keep`.
    #[serde(default)]
    pub unknown: Unknown,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum SubjectKind {
    Part,
    Link,
    Document,
}

/// What a subject the graph does not have becomes.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Unknown {
    /// It stays a part or a link; the page lists it and draws no mark.
    #[default]
    Keep,
    /// It is about the document; its id is put before the message unless it is the
    /// document's name.
    Document,
}

#[derive(Debug, Clone, Default, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Presentation {
    #[serde(default)]
    pub families: BTreeMap<String, Family>,
    #[serde(default)]
    pub vocabulary: BTreeMap<String, String>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Family {
    pub blocks: Vec<String>,
    pub colour: String,
    pub icon: String,
}

/// Reads a manifest from its YAML text: validates it against the schema, then decodes it.
/// Every schema violation is one error, named by the place in the manifest.
pub fn parse(text: &str) -> Result<Manifest, Vec<Issue>> {
    let value: Value = serde_yaml_ng::from_str(text).map_err(|error| {
        vec![Issue::new(
            "manifest_unreadable",
            "manifest",
            format!("the manifest is no YAML document: {error}"),
        )]
    })?;
    validate(&value)?;
    let manifest: Manifest = serde_json::from_value(value).map_err(|error| {
        vec![Issue::new(
            "manifest_invalid",
            "manifest",
            format!("the manifest does not decode: {error}"),
        )]
    })?;
    if manifest.blocks.is_none() && manifest.extends.is_none() {
        return Err(vec![Issue::new(
            "manifest_invalid",
            "manifest",
            "at /: the manifest names no `blocks`; only a manifest that `extends` a pack may leave them out, to inherit the base's",
        )]);
    }
    let mut issues = Vec::new();
    if let Some(verbs) = manifest.tool.as_ref().map(|t| &t.verbs) {
        let batches = [
            ("check", verbs.check.as_ref().and_then(|c| c.batch.as_ref())),
            (
                "simulate",
                verbs.simulate.as_ref().and_then(|s| s.batch.as_ref()),
            ),
        ];
        for class in verbs.check.iter().flat_map(|c| c.classes.keys()) {
            if !manifest.documents.iter().any(|d| &d.class == class) {
                issues.push(Issue::new(
                    "manifest_invalid",
                    "manifest",
                    format!(
                        "at /tool/verbs/check/classes/{class}: the manifest declares no document class {class}; its arguments would check nothing"
                    ),
                ));
            }
        }
        for (verb, batch) in batches {
            if let Some(batch) = batch
                && !(2..=BATCH_LIMIT_MAX).contains(&batch.limit)
            {
                issues.push(Issue::new(
                    "manifest_invalid",
                    "manifest",
                    format!(
                        "at /tool/verbs/{verb}/batch/limit: {} is outside 2 to {BATCH_LIMIT_MAX}; past the length of a command line a whole batch fails",
                        batch.limit
                    ),
                ));
            }
        }
    }
    if let Some(directions) = manifest.kpis.as_ref().and_then(|k| k.directions.as_ref()) {
        for word in directions
            .higher
            .iter()
            .filter(|w| directions.lower.contains(w))
        {
            issues.push(Issue::new(
                "manifest_invalid",
                "manifest",
                format!(
                    "at /kpis/directions: the word {word} is in both higher and lower; a KPI of that direction would be better both ways"
                ),
            ));
        }
    }
    for (c, class) in manifest.documents.iter().enumerate() {
        for (v, view) in class.views.iter().enumerate() {
            let Some(Collapse::Blocks(collapse)) = &view.collapse else {
                continue;
            };
            for (g, group) in collapse.groups.iter().enumerate() {
                if collapse.groups[..g].iter().any(|o| o.block == group.block) {
                    issues.push(Issue::new(
                        "manifest_invalid",
                        "manifest",
                        format!(
                            "at /documents/{c}/views/{v}/collapse/groups/{g}: the block {} is grouped twice; a part would be in two boxes, or one entry would be dead",
                            group.block
                        ),
                    ));
                }
            }
        }
    }
    issues.extend(sequence_issues(&manifest));
    if !issues.is_empty() {
        return Err(issues);
    }
    Ok(manifest)
}

/// What refuses the `sequences` of a class: a class `ignore` that lists the key `at` (the
/// sequences would be read and ignored at once), and a name of `findings` that no finding list
/// of the check maps in its `fields` (no finding would ever bind, [`binding_issues`]). A
/// manifest that inherits its tool through `extends` is checked against the tool it inherits
/// when the inheritance is resolved ([`crate::pack::inherit`], D243).
fn sequence_issues(manifest: &Manifest) -> Vec<Issue> {
    let inherited = manifest.tool.is_none() && manifest.extends.is_some();
    let mut issues = Vec::new();
    for (c, class) in manifest.documents.iter().enumerate() {
        let Some(sequences) = &class.sequences else {
            continue;
        };
        if class.ignore.contains(&sequences.at) {
            issues.push(Issue::new(
                "manifest_invalid",
                "manifest",
                format!(
                    "at /documents/{c}/ignore: the class reads the key {} as its sequences (sequences.at); it cannot be ignored too",
                    sequences.at
                ),
            ));
        }
    }
    if !inherited {
        issues.extend(binding_issues(manifest));
    }
    issues
}

/// A name of a class's `sequences.findings` that no finding list of the manifest's check maps
/// in its `fields`, against the tool the manifest has: its own, or the one it inherited.
pub fn binding_issues(manifest: &Manifest) -> Vec<Issue> {
    let mapped: BTreeSet<&str> = manifest
        .tool
        .as_ref()
        .and_then(|t| t.verbs.check.as_ref())
        .map(|c| {
            c.findings
                .iter()
                .flat_map(|l| l.fields.keys().map(String::as_str))
                .collect()
        })
        .unwrap_or_default();
    let mut issues = Vec::new();
    for (c, class) in manifest.documents.iter().enumerate() {
        let Some(bind) = class.sequences.as_ref().and_then(|s| s.findings.as_ref()) else {
            continue;
        };
        for (word, field) in [
            ("by", &bind.by),
            ("part", &bind.part),
            ("reason", &bind.reason),
        ] {
            if !mapped.contains(field.as_str()) {
                issues.push(Issue::new(
                    "manifest_invalid",
                    "manifest",
                    format!(
                        "at /documents/{c}/sequences/findings/{word}: no finding list of the check maps the field {field} in its fields; no finding would bind to a sequence"
                    ),
                ));
            }
        }
    }
    issues
}

/// Whether a view's `carries` selects a link of the name `name`: `carries` is empty, or an entry
/// equals the name, or an entry ends in `*` and the name starts with the text before it. A link
/// without a name is selected only by an empty `carries`.
pub fn carries_selects(carries: &[String], name: Option<&str>) -> bool {
    if carries.is_empty() {
        return true;
    }
    let Some(name) = name else {
        return false;
    };
    carries.iter().any(|c| match c.strip_suffix('*') {
        Some(prefix) => name.starts_with(prefix),
        None => c == name,
    })
}

/// Whether a view's `where` selects a part with the fields `fields` (every field but the one
/// `blocks.field` read the block word from when that is `block`; a listed field such as `kind`
/// is read as its raw word, not as the block it resolves to):
/// for each entry the part's field is a scalar whose text (a string as it is, a number or a
/// boolean as its text) is one of the entry's values. A part without the field, or with a list,
/// a mapping or null in it, is not selected. An empty `where` selects every part.
pub fn where_selects(
    r#where: &BTreeMap<String, Vec<String>>,
    fields: &serde_json::Map<String, Value>,
) -> bool {
    r#where.iter().all(|(field, values)| {
        let text = match fields.get(field) {
            Some(Value::String(s)) => s.clone(),
            Some(Value::Number(n)) => n.to_string(),
            Some(Value::Bool(b)) => b.to_string(),
            _ => return false,
        };
        values.contains(&text)
    })
}

/// The value a group's `by` names in a part with the fields `fields` (D350, D351, D358), read by
/// the layout and by `metaspec pack check` alike: the items of [`group_by_items`] joined with
/// `, `. `None` when the path does not resolve; the empty text for no value.
pub fn group_by_value(fields: &serde_json::Map<String, Value>, by: &str) -> Option<String> {
    group_by_items(fields, by).map(|items| items.join(", "))
}

/// The items a group's `by` names in a part with the fields `fields` (D350, D351, D357, D358):
/// the identity of the part's group (D359). `by` is a path: an exact key of `fields` first, else
/// keys joined with `.`, a segment of plain digits equal to `i.to_string()` a position `i` in a
/// list ([`crate::graph::Marker`]'s convention; `+0`, `01` read nothing on a list), any segment
/// a key on a mapping. `None` when the path does not resolve (a segment is not there); else the
/// items: a scalar is one, its text (a string as it is, a number or a boolean as its text); a
/// list of scalars is a set, its items' texts deduplicated and sorted by their bytes. A mapping,
/// null, an empty text, an empty list and a list with an item that is no scalar or an empty text
/// resolve with no item: no value.
pub fn group_by_items(fields: &serde_json::Map<String, Value>, by: &str) -> Option<Vec<String>> {
    let value = match fields.get(by) {
        Some(value) => value,
        None => {
            let mut segments = by.split('.');
            let first = fields.get(segments.next()?)?;
            segments.try_fold(first, |value, segment| match value {
                Value::Object(map) => map.get(segment),
                Value::Array(items) => segment
                    .parse::<usize>()
                    .ok()
                    .filter(|i| i.to_string() == segment)
                    .and_then(|i| items.get(i)),
                _ => None,
            })?
        }
    };
    let scalar = |value: &Value| match value {
        Value::String(s) => Some(s.clone()),
        Value::Number(n) => Some(n.to_string()),
        Value::Bool(b) => Some(b.to_string()),
        _ => None,
    };
    let mut items = match value {
        Value::Array(items) => items
            .iter()
            .map(|item| scalar(item).filter(|s| !s.is_empty()))
            .collect::<Option<Vec<String>>>()
            .unwrap_or_default(),
        other => scalar(other).into_iter().collect(),
    };
    items.retain(|s| !s.is_empty());
    items.sort();
    items.dedup();
    Some(items)
}

/// The `blocks` of a manifest that names none, for [`Manifest::blocks`].
static NO_BLOCKS: Blocks = Blocks {
    path: String::new(),
    strip_prefix: None,
    field: Vec::new(),
    aliases: BTreeMap::new(),
    contracts: None,
};

/// Validates a manifest, already read into JSON, against the schema of `metaspec-pack/1`.
pub fn validate(value: &Value) -> Result<(), Vec<Issue>> {
    if let Some(format) = value.get("format").and_then(Value::as_str)
        && format != FORMAT
    {
        return Err(vec![Issue::new(
            "manifest_format",
            "manifest",
            format!("the manifest is in format {format}; this metaspec reads {FORMAT}"),
        )]);
    }
    let schema: Value = serde_json::from_str(SCHEMA).expect("the manifest schema is JSON");
    let validator = jsonschema::validator_for(&schema).expect("the manifest schema compiles");
    let issues: Vec<Issue> = validator
        .iter_errors(value)
        .map(|error| {
            let at = error.instance_path().to_string();
            let at = if at.is_empty() { String::from("/") } else { at };
            Issue::new("manifest_invalid", "manifest", format!("at {at}: {error}"))
        })
        .collect();
    if issues.is_empty() {
        Ok(())
    } else {
        Err(issues)
    }
}

impl Manifest {
    /// The `blocks` section. A loaded pack's manifest always has one, its own or the one it
    /// inherits; a manifest read alone that leaves it out (it `extends` a pack) has an empty one.
    pub fn blocks(&self) -> &Blocks {
        self.blocks.as_ref().unwrap_or(&NO_BLOCKS)
    }

    /// The levels of adoption the manifest declares, cheapest first; the last is the highest.
    pub fn level(&self) -> &'static str {
        if self
            .tool
            .as_ref()
            .is_some_and(|t| t.verbs.simulate.is_some())
        {
            "L4"
        } else if self.tool.as_ref().is_some_and(|t| t.verbs.check.is_some()) {
            "L3"
        } else if !self.documents.is_empty() {
            "L2"
        } else if self.kpis.is_some() {
            "L1"
        } else {
            "L0"
        }
    }
}
