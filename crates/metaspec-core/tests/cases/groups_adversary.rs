//! Adversarial cases of block groups in `metaspec pack check`: what the group cases do not say.

use super::common::{codes, load_pack, load_with_aliases_and, packs};
use metaspec_core::manifest::{Collapse, CollapseBlocks, CollapseGroup};

/// A group named by an alias word with a `by` that the parts of the alias's block have: the
/// warning is the alias, and no second warning says that no part of the block has the field.
#[test]
fn group_adversary_alias_word_with_a_field_its_block_has_is_one_warning() {
    let mut tested = 0;
    for (name, dir) in packs() {
        let pack = load_pack(&dir).1.expect("loads");
        let class = &pack.manifest.documents[0];
        // A part of the first class with a block and a field.
        let Some((block, field)) = pack.documents[0]
            .iter()
            .filter_map(|d| d.value.as_ref())
            .flat_map(|v| metaspec_core::graph::read(class, "d.yaml", v).parts)
            .find_map(|p| Some((p.block?, p.fields.keys().next()?.clone())))
        else {
            continue;
        };
        let (report, _) = load_with_aliases_and(&dir, &[("zz_alias_word", block.as_str())], |m| {
            let view = m.documents[0].views.first_mut().expect("a view");
            view.blocks.clear();
            view.hubs = None;
            view.collapse = Some(Collapse::Blocks(CollapseBlocks {
                blocks: Vec::new(),
                groups: vec![CollapseGroup {
                    block: String::from("zz_alias_word"),
                    by: Some(field.clone()),
                }],
            }));
        });
        assert_eq!(
            codes(&report.warnings),
            vec!["view_alias_block"],
            "{name}: the parts of {block} have {field}: {:?}",
            report.warnings
        );
        tested += 1;
    }
    assert!(tested >= 1, "a fixture part with a field");
}
