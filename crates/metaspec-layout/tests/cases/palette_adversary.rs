//! Adversary cases for story:graph-theme-tokens: the palette's colours are what the contrast
//! test reads them as. `contrast` reads a digit that is not hex as 0, so a tone that is no CSS
//! colour can pass it; the docs site and the element then draw it as an invalid value.

use metaspec_layout::palette::{COLOURS, DARK, LIGHT, Page};

fn page_colours(p: &Page) -> [(&'static str, &'static str); 13] {
    [
        ("background", p.background),
        ("text", p.text),
        ("muted", p.muted),
        ("line", p.line),
        ("band", p.band),
        ("finding", p.finding),
        ("finding_text", p.finding_text),
        ("link", p.link),
        ("live_ok", p.live_ok),
        ("live_info", p.live_info),
        ("live_warn", p.live_warn),
        ("live_bad", p.live_bad),
        ("live_idle", p.live_idle),
    ]
}

fn is_hex6(s: &str) -> bool {
    s.len() == 7
        && s.starts_with('#')
        && s[1..]
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

/// adv:palette-hex: every page colour and live tone of both themes and every fill and stroke is
/// `#rrggbb` in lower case, the form the contrast test and the site's palette.css readers take.
#[test]
fn adv_palette_hex_every_colour_of_both_themes_is_a_lower_case_rrggbb() {
    let mut bad = Vec::new();
    for (theme, page) in [("light", &LIGHT), ("dark", &DARK)] {
        for (name, v) in page_colours(page) {
            if !is_hex6(v) {
                bad.push(format!("{theme} {name} {v}"));
            }
        }
    }
    for c in COLOURS {
        for (what, v) in [
            ("light_fill", c.light_fill),
            ("light_stroke", c.light_stroke),
            ("dark_fill", c.dark_fill),
            ("dark_stroke", c.dark_stroke),
        ] {
            if !is_hex6(v) {
                bad.push(format!("{} {what} {v}", c.name));
            }
        }
    }
    assert_eq!(bad, Vec::<String>::new());
    assert!(!is_hex6("#16a34g") && !is_hex6("#16A34A") && !is_hex6("#fff"));
}
