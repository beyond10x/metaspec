//! Adversary cases for contract blocks (story:contract-blocks): the contract layer against the
//! layers of the blocks. No word of a pack is named.

use super::common::packs;
use metaspec_core::pack::{Block, Layer};
use metaspec_layout::Style;

/// `blocks.contracts.layer` takes any number. When it is the number of a layer of the blocks
/// under another name, the legend has two groups ("<n> <domain layer>", "<n> <contract layer>")
/// in one colour, and nothing warns: a reader cannot tell the contract blocks from the blocks of
/// that layer. Measured on cloudspec with `layer.number: 2`: "2 contracts" and "2 infrastructure"
/// both violet, every acceptance row green. On each fixture pack, fewer layers than colours.
#[test]
fn contract_blocks_adversary_a_contract_layer_on_a_used_number_is_told_apart() {
    for (name, base) in packs() {
        let mut pack = base.clone();
        pack.manifest.presentation = None;
        let first = pack
            .blocks
            .iter()
            .find_map(|b| b.layer.clone())
            .unwrap_or_else(|| panic!("{name}: a block in a layer"));
        let number = first.number;
        let domain_block = pack
            .blocks
            .iter()
            .find(|b| b.layer.as_ref().is_some_and(|l| l.number == number))
            .unwrap()
            .name
            .clone();
        pack.contracts = vec![Block {
            name: String::from("zz_contract_one"),
            domain: String::from("zz_contract_one"),
            layer: Some(Layer {
                number,
                name: String::from("zz_contract_layer"),
            }),
        }];
        let style = Style::of_pack(&pack);
        let c = style.block(Some("zz_contract_one"));
        let d = style.block(Some(&domain_block));
        assert_ne!(c.group, d.group, "{name}: two groups");
        assert_ne!(
            c.colour, d.colour,
            "{name}: the groups {:?} and {:?} share the colour {}",
            c.group, d.group, c.colour
        );
    }
}
