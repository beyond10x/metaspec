//! The check of every document of a pack, run once per run of a question for every measure that
//! reads it (`Input::check_pass`).
//!
//! The pass runs the check adapter of the manifest on every readable document of every
//! `parts-links/1` class, as `metaspec render` runs it: the tool only where the user trusts it
//! (the state directory of the input), each run under the input's deadline, the answer mapped by
//! the adapter of the document's class, with the document as metaspec draws it. A pass that
//! cannot run at all (the manifest declares no check adapter, or the user has not trusted the
//! tool) is an error naming what is missing; a document whose check did not answer is kept with
//! its state, and has no values.

use super::registry::Input;
use crate::graph;
use crate::manifest::{Expect, Shape};
use crate::tool::{self, Check, CheckState};

/// The gap of a manifest without the verb `check`.
pub const NO_CHECK_ADAPTER: &str =
    "the manifest declares no check adapter (`tool.verbs.check`), so no document is checked";

/// The gap of a tool the user has not trusted.
pub const NOT_TRUSTED: &str =
    "the tool of the pack is not trusted, so no document is checked; `metaspec trust` trusts it";

/// The check of one document.
#[derive(Debug, Clone, PartialEq)]
pub struct Checked {
    /// The document class of the manifest that holds the document.
    pub class: String,
    /// The class's `expect`: `Some(Invalid)` for a broken example.
    pub expect: Option<Expect>,
    /// The document's path, relative to the pack.
    pub path: String,
    pub check: Check,
}

/// What the check of every document answered, in the order of the classes and documents of
/// the pack.
#[derive(Debug, Clone, PartialEq)]
pub struct CheckPass {
    pub documents: Vec<Checked>,
}

impl CheckPass {
    /// The documents whose check answered.
    pub fn ran(&self) -> impl Iterator<Item = &Checked> {
        self.documents
            .iter()
            .filter(|d| d.check.state == CheckState::Ran)
    }
}

/// Runs the check of every document of the input's pack.
pub fn run(input: &Input<'_>) -> Result<CheckPass, String> {
    let pack = input.pack;
    let Some(tool_section) = &pack.manifest.tool else {
        return Err(NO_CHECK_ADAPTER.to_string());
    };
    if tool_section.verbs.check.is_none() {
        return Err(NO_CHECK_ADAPTER.to_string());
    }
    if !input
        .state
        .is_some_and(|state| tool::trusted(state, &pack.root, tool_section))
    {
        return Err(NOT_TRUSTED.to_string());
    }
    let blocks = pack.manifest.blocks();
    let mut documents = Vec::new();
    for (class, found) in pack.manifest.documents.iter().zip(&pack.documents) {
        if class.shape != Shape::PartsLinks {
            continue;
        }
        for document in found {
            let Some(value) = &document.value else {
                continue;
            };
            let graph = graph::read_with_aliases(
                class,
                &document.path,
                value,
                &blocks.fields(),
                &blocks.aliases,
            );
            let check = tool::check(
                pack,
                &document.path,
                Some(&graph),
                input.state,
                input.deadline,
            );
            documents.push(Checked {
                class: class.class.clone(),
                expect: class.expect,
                path: document.path.clone(),
                check,
            });
        }
    }
    Ok(CheckPass { documents })
}
