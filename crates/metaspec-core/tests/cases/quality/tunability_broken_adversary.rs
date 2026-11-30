//! Adversary cases of `story:tunability-broken-examples`, measured on the test's own copy of
//! each fixture pack. The wants are written from the story's decisions: D621 gives both L2 gaps
//! the words "apart from classes of broken examples", the gap of a share over classes that hold
//! no document among them. No word of a pack is written here: names come from the loaded pack.

use super::super::common::{copy_dir, load_pack, packs, scratch};
use metaspec_core::Pack;
use metaspec_core::manifest::{Expect, Shape};
use metaspec_core::quality::registry::{self, Input};
use metaspec_core::quality::report::Outcome;
use std::path::Path;
use std::time::Duration;

const DOCUMENTS: &str = "tunability.documents";

fn pack_of(dir: &Path) -> Pack {
    let (report, pack) = load_pack(dir);
    pack.unwrap_or_else(|| panic!("{} loads: {:?}", dir.display(), report.errors))
}

fn measure(id: &str, pack: &Pack) -> Outcome {
    let module = registry::entry(id).unwrap_or_else(|| panic!("{id} is registered"));
    (module.measure)(id, &Input::new(pack, None, Duration::from_secs(5)))
}

/// The paths of the documents of the `parts-links/1` classes that are no broken examples.
fn counted(pack: &Pack) -> Vec<String> {
    pack.manifest
        .documents
        .iter()
        .zip(&pack.documents)
        .filter(|(c, _)| c.shape == Shape::PartsLinks && c.expect != Some(Expect::Invalid))
        .flat_map(|(_, docs)| docs.iter().map(|d| d.path.clone()))
        .collect()
}

/// D621: the gap of a share over classes that hold no document says that the classes of broken
/// examples are left out, also when such a class still holds its documents.
#[test]
fn tunability_broken_adversary_a_share_over_no_document_names_the_broken_examples() {
    for (name, dir) in packs() {
        let copy = scratch(&format!("tunability-broken-adv-empty-{name}")).join(&name);
        copy_dir(&dir, &copy);
        for path in counted(&pack_of(&copy)) {
            std::fs::remove_file(copy.join(&path)).unwrap();
        }
        let pack = pack_of(&copy);
        assert!(counted(&pack).is_empty(), "{name}");
        match measure(DOCUMENTS, &pack) {
            Outcome::Gap { gap, needs } => {
                assert_eq!(needs.as_deref(), Some("L2"), "{name}: {gap}");
                assert!(gap.contains("parts-links/1"), "{name}: {gap}");
                assert!(
                    gap.contains("apart from classes of broken examples"),
                    "{name}: {gap}"
                );
            }
            other => panic!("{name}: a share over no document is {other:?}"),
        }
    }
}
