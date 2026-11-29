//! Adversarial cases of the pack check for views of layout `matrix`.

use super::common::{codes, load_changed, load_pack, packs};
use metaspec_core::manifest::{Collapse, CollapseBlocks, CollapseGroup, Hubs, Layout};

/// A matrix drops `hubs` (`ViewSpec::from`), so a block in `hubs.blocks` and in
/// `collapse.groups` does make a group in a matrix (the layout case
/// `matrix_adv_hub_block_in_groups_makes_a_group_in_a_matrix`). The pack check still warns
/// `view_group_hub`, "its parts stay hubs and make no group": the warning says the opposite of
/// what the view draws. Only `view_hubs_matrix` holds.
#[test]
fn matrix_adv_group_hub_warning_matches_the_matrix() {
    for (name, dir) in packs() {
        let pack = load_pack(&dir).1.expect("loads");
        let class = &pack.manifest.documents[0];
        let block = pack.documents[0]
            .iter()
            .filter_map(|d| d.value.as_ref())
            .flat_map(|v| metaspec_core::graph::read(class, "d.yaml", v).parts)
            .find_map(|p| p.block)
            .expect("a part with a block");
        let report = load_changed(&dir, |m| {
            let view = m.documents[0].views.first_mut().expect("a view");
            view.layout = Layout::Matrix;
            view.blocks.clear();
            view.wrap = None;
            view.targets = None;
            view.hubs = Some(Hubs {
                blocks: vec![block.clone()],
                ..Default::default()
            });
            view.collapse = Some(Collapse::Blocks(CollapseBlocks {
                blocks: Vec::new(),
                groups: vec![CollapseGroup {
                    block: block.clone(),
                    by: None,
                }],
            }));
        })
        .0;
        assert!(report.valid, "{name}");
        let mut got = codes(&report.warnings);
        got.sort_unstable();
        assert_eq!(
            got,
            vec!["view_hubs_matrix"],
            "{name}: {:?}",
            report.warnings
        );
    }
}
