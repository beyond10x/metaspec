//! Adversarial cases of a group's `by` read as a path (`story:group-by-path`): what the cases of
//! `manifest::group_by_value` do not say.

use metaspec_core::manifest::group_by_value;

/// D350: a number segment is a position in a list by the convention of `Marker.path`, which
/// writes a position as `i.to_string()` (`graph.rs`, `unmark`): digits, no sign, no leading
/// zero. `+0` and `01` are no position of that convention, and on a mapping the same segment
/// reads the key with that text, so on a list it reads nothing.
#[test]
fn group_by_path_adversary_position_is_written_as_a_marker_writes_it() {
    let fields = serde_json::json!({
        "nest": {
            "list": ["zz_a", "zz_b"],
            "map": { "01": "zz_key" },
        },
    });
    let fields = fields.as_object().unwrap();
    let at = |path: &str| group_by_value(fields, path);
    assert_eq!(at("nest.list.0").as_deref(), Some("zz_a"), "a position");
    assert_eq!(
        at("nest.map.01").as_deref(),
        Some("zz_key"),
        "on a mapping, `01` is the key `01`"
    );
    assert_eq!(
        at("nest.list.+0"),
        None,
        "`+0` is no position of Marker.path"
    );
    assert_eq!(
        at("nest.list.01"),
        None,
        "`01` is no position of Marker.path"
    );
}
