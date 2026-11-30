//! How much a pack offers to optimize: the places its documents mark for a search, read with the
//! search's own [`Space::read`] over every document of the classes of shape `parts-links/1`, with
//! the manifest's block fields and aliases, as `search::run` reads them. Measure and search
//! cannot disagree. The classes of broken examples (`expect: invalid`) take no part, as in the
//! metadata measures (D570, D620); a search may still take such a document (D622).
//!
//! A document a search takes has a place and a space it can number; one whose points pass
//! u64::MAX ([`Space::too_large`]) the search refuses, and here its places are passed over with
//! the reason `space too large to search` (D433).
//!
//! - `tunability.dimensions`: the places of the documents a search takes; behind, one per place,
//!   `<document>#<subject>:<path> <n> values` (kind `place`).
//! - `tunability.documents`: the documents a search takes over the documents; behind, the
//!   others (kind `document`).
//! - `tunability.space`: the sum of [`Space::size`] over the documents a search takes,
//!   saturating; behind, `<document> <points>` (kind `document`).
//! - `tunability.ignored`: the marks a search passes over ([`Space::ignored`], every mark nested
//!   in a mark among them, D432) and the places of a space too large; behind,
//!   `<document>#<subject>:<path> <reason>` (kind `place`). `dimensions + ignored` is every
//!   mapping of exactly `value` and `vary` of the documents.
//!
//! A document whose value is no mapping takes no part. A manifest without `tool.verbs.check`
//! makes the four rows gaps that need L3 (a search needs the check); a manifest without a class
//! of shape `parts-links/1` but classes of broken examples makes them gaps that need L2 (D621).
//! Nothing runs: no tool, no `ess`.

use crate::manifest::{Expect, Shape};
use crate::quality::registry::{Input, Module};
use crate::quality::report::{Behind, Outcome};
use crate::search::space::Space;
use serde_json::{Number, Value};

/// The measures of this file.
pub const MODULE: Module = Module {
    file: "spec/tunability.rs",
    measure,
    built,
};

const DIMENSIONS: &str = "tunability.dimensions";
const DOCUMENTS: &str = "tunability.documents";
const SPACE: &str = "tunability.space";
const IGNORED: &str = "tunability.ignored";

/// The reason a place of a document whose space is too large is passed over (D433).
const TOO_LARGE: &str = "space too large to search";

fn built(id: &str) -> bool {
    [DIMENSIONS, DOCUMENTS, SPACE, IGNORED].contains(&id)
}

fn measure(id: &str, input: &Input<'_>) -> Outcome {
    if !built(id) {
        return Outcome::not_built();
    }
    let pack = input.pack;
    let manifest = &pack.manifest;
    if manifest
        .tool
        .as_ref()
        .and_then(|t| t.verbs.check.as_ref())
        .is_none()
    {
        return Outcome::gap(
            Some("L3"),
            "the manifest declares no adapter for the verb check (tool.verbs.check), which a search needs",
        );
    }
    // The classes of broken examples (`expect: invalid`) take no part, as in metadata (D620).
    let classes: Vec<_> = manifest
        .documents
        .iter()
        .zip(&pack.documents)
        .filter(|(class, _)| {
            class.shape == Shape::PartsLinks && class.expect != Some(Expect::Invalid)
        })
        .collect();
    if classes.is_empty() {
        return Outcome::gap(
            Some("L2"),
            "the manifest has no document class of shape parts-links/1, apart from classes of broken examples, whose documents a search varies",
        );
    }
    let blocks = manifest.blocks();
    let fields = blocks.fields();
    let spaces: Vec<(&str, Space)> = classes
        .iter()
        .flat_map(|(class, documents)| documents.iter().map(move |d| (*class, d)))
        .filter_map(|(class, d)| match &d.value {
            Some(value @ Value::Object(_)) => Some((
                d.path.as_str(),
                Space::read(class, &d.path, value, &fields, &blocks.aliases),
            )),
            _ => None,
        })
        .collect();
    // The documents a search takes: a place, and a space it can number (D433).
    let searched = |s: &Space| !s.places.is_empty() && !s.too_large();
    match id {
        DIMENSIONS => {
            let behind: Vec<Behind> = spaces
                .iter()
                .filter(|(_, s)| searched(s))
                .flat_map(|(path, space)| {
                    space.places.iter().map(move |p| {
                        Behind::new(
                            "place",
                            format!("{path}#{}:{} {} values", p.subject, p.path, p.range.len()),
                        )
                    })
                })
                .collect();
            Outcome::count(behind.len(), behind)
        }
        DOCUMENTS => {
            let with = spaces.iter().filter(|(_, s)| searched(s)).count();
            let behind = spaces
                .iter()
                .filter(|(_, s)| !searched(s))
                .map(|(path, _)| Behind::new("document", *path))
                .collect();
            Outcome::share(
                with,
                spaces.len(),
                behind,
                Some("L2"),
                "the classes of shape parts-links/1, apart from classes of broken examples, hold no document",
            )
        }
        SPACE => {
            let mut points = 0u64;
            let mut behind = Vec::new();
            for (path, space) in spaces.iter().filter(|(_, s)| searched(s)) {
                let size = space.size();
                points = points.saturating_add(size);
                behind.push(Behind::new("document", format!("{path} {size}")));
            }
            Outcome::Value {
                value: Number::from(points),
                behind,
            }
        }
        _ => {
            let behind: Vec<Behind> = spaces
                .iter()
                .flat_map(|(path, space)| {
                    let too_large = space
                        .places
                        .iter()
                        .filter(|_| space.too_large())
                        .map(|p| (p.subject.as_str(), p.path.as_str(), TOO_LARGE));
                    let ignored = space
                        .ignored
                        .iter()
                        .map(|i| (i.subject.as_str(), i.path.as_str(), i.reason.as_str()));
                    too_large.chain(ignored).map(move |(subject, at, reason)| {
                        Behind::new("place", format!("{path}#{subject}:{at} {reason}"))
                    })
                })
                .collect();
            Outcome::count(behind.len(), behind)
        }
    }
}
