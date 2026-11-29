//! Adversary cases of `story:keyed-figures`: a figure counts in the order "by its id, axis and
//! subject" (`order::dominates`, design D274), but the order keys it by its name `<id> of <axis>
//! <subject>`, a string that two different figures, or a KPI value and a figure, can share; and a
//! figure gates through its catalogue row's `gate`, which no other case reads from a row. The
//! scores of the order cases are written by hand with invented ids. No word of a pack is written
//! here.

use super::common::{load_pack, packs};
use metaspec_core::adapter::Values;
use metaspec_core::search::{order, score, simulate};
use metaspec_core::tool::{self, CheckState};
use serde_json::{Number, Value, json};
use std::collections::BTreeMap;

/// A valid score that ran, with the KPI values `kpis` and the figures `(id, axis, subject, value,
/// direction, gate)`.
fn ran(kpis: Value, figures: &[(&str, &str, &str, i64, &str, bool)]) -> score::Score {
    let figures: Vec<Value> = figures
        .iter()
        .map(|(id, axis, subject, value, direction, gate)| {
            json!({"id": id, "axis": axis, "subject": subject, "value": value,
                   "direction": direction, "gate": gate, "source": "simulate"})
        })
        .collect();
    serde_json::from_value(json!({
        "format": "metaspec-score/1", "pack": "zz", "document": "zz.yaml", "state": "ran",
        "valid": true, "gated": 0,
        "findings": {"format": "metaspec-findings/1", "valid": true, "findings": []},
        "kpis": kpis, "figures": figures
    }))
    .unwrap()
}

#[test]
fn search_figures_adv_two_figures_of_two_axes_whose_names_are_alike_are_both_ordered() {
    // Axis "zz_a", subject "zz_b zz_c" and axis "zz_a zz_b", subject "zz_c": two figures by id,
    // axis and subject, one name "zz_k of zz_a zz_b zz_c". The candidate is better on the first
    // and much worse on the second: it must not dominate.
    let base = ran(
        json!([]),
        &[
            ("zz_k", "zz_a", "zz_b zz_c", 5, "lower", false),
            ("zz_k", "zz_a zz_b", "zz_c", 5, "lower", false),
        ],
    );
    let cand = ran(
        json!([]),
        &[
            ("zz_k", "zz_a", "zz_b zz_c", 4, "lower", false),
            ("zz_k", "zz_a zz_b", "zz_c", 9, "lower", false),
        ],
    );
    assert!(
        !order::dominates(&cand, &base),
        "worse on the figure of axis \"zz_a zz_b\", yet it dominates: {:?}",
        score::compare(&base, &cand)
    );
    assert_eq!(
        score::compare(&base, &cand).len(),
        2,
        "one verdict per figure"
    );
}

#[test]
fn search_figures_adv_a_kpi_value_named_like_a_figure_does_not_hide_the_figure_from_the_gate() {
    // The tool answers a whole-document value whose id has no catalogue row (direction none, not
    // refused) and reads like the name of a gated figure. The figure is worse: the gate fails.
    let kpi = json!([{"id": "zz_k of zz_a zz_s", "value": 1, "direction": "none", "gate": false,
                      "source": "simulate"}]);
    let base = ran(kpi.clone(), &[("zz_k", "zz_a", "zz_s", 5, "lower", true)]);
    let mut worse = ran(kpi, &[("zz_k", "zz_a", "zz_s", 9, "lower", true)]);
    assert!(
        !score::gate_failed(&base, &worse).is_empty(),
        "a gated figure that is worse fails the gate: {:?}",
        score::compare(&base, &worse)
    );
    score::gate(&base, &mut worse);
    assert_eq!(worse.feasible, Some(false));
}

/// The score of a check that ran and found nothing, joined with a simulation that answered no
/// whole-document value and the figure `id` of subject zz_s on axis zz_axis at `value`.
fn joined(pack: &metaspec_core::Pack, id: &str, value: u64) -> score::Score {
    let check = tool::Check {
        state: CheckState::Ran,
        message: None,
        result: Some(tool::Findings {
            format: tool::FINDINGS_FORMAT.to_string(),
            valid: true,
            findings: Vec::new(),
            counts: None,
            kpis: None,
        }),
    };
    let figures = BTreeMap::from([(
        String::from("zz_axis"),
        BTreeMap::from([(
            String::from("zz_s"),
            BTreeMap::from([(id.to_string(), Number::from(value))]),
        )]),
    )]);
    simulate::join(
        pack,
        score::of_check(pack, "doc.yaml", check),
        tool::Simulation {
            state: CheckState::Ran,
            message: None,
            values: Some(Values {
                kpis: BTreeMap::new(),
                per_part: BTreeMap::new(),
                figures,
            }),
            answer: None,
        },
    )
}

#[test]
fn search_figures_adv_a_figure_of_a_gated_row_gates_through_the_row_and_a_count_is_no_figure() {
    for (name, dir) in packs() {
        let (_, pack) = load_pack(&dir);
        let mut pack = pack.unwrap();
        let words = pack.manifest.kpis.as_ref().unwrap().direction_words();
        let (id, lower) = pack
            .kpis
            .iter()
            .find_map(|r| {
                let word = r.get("direction")?.as_str()?;
                let lower = words.lower.iter().any(|w| w == word);
                let higher = words.higher.iter().any(|w| w == word);
                (r.get("gate") == Some(&Value::Bool(true)) && (lower || higher))
                    .then(|| (r["id"].as_str().unwrap().to_string(), lower))
            })
            .unwrap_or_else(|| panic!("{name}: a gated row with a direction"));
        let (good, bad) = if lower { (1, 9) } else { (9, 1) };

        let base = joined(&pack, &id, good);
        let mut worse = joined(&pack, &id, bad);
        let figures = worse.figures.clone().unwrap_or_default();
        assert_eq!(figures.len(), 1, "{name}: {figures:?}");
        assert!(
            figures[0].gate,
            "{name}: the row of {id} gates: {figures:?}"
        );
        let want = if lower { "lower" } else { "higher" };
        assert_eq!(
            serde_json::to_value(figures[0].direction).unwrap(),
            json!(want),
            "{name}"
        );
        let name_of = format!("{id} of zz_axis zz_s");
        assert_eq!(score::gate_failed(&base, &worse), vec![name_of], "{name}");
        score::gate(&base, &mut worse);
        assert_eq!(worse.feasible, Some(false), "{name}");
        assert!(order::better(&base, &worse), "{name}");

        // An id the manifest lists in counts enters no score, as a figure neither.
        pack.manifest.counts = vec![id.clone()];
        assert_eq!(joined(&pack, &id, bad).figures, None, "{name}");
    }
}
