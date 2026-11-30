//! The one integration-test binary of the metaspec command line. Each test runs the built
//! binary on the fixture packs; `pack check` compiles a fixture's blocks with `ess` (a few
//! milliseconds each). A fixture pack's manifest is `fixtures/manifests/<name>.yaml`, given
//! with `--manifest`; the pack directory is given with `--pack`.

mod band_order;
mod block_field_adversary;
mod cards;
mod cards_adversary;
mod check_companions;
mod check_companions_adversary;
mod contract_blocks;
mod diff;
mod document_links;
mod document_links_adversary;
mod finding_outcome;
mod focus;
mod focus_adversary;
mod focus_fold;
mod focus_fold_adversary;
mod kpi_catalogues_adversary;
mod lanes;
mod matrix_adversary;
mod matrix_counts;
mod matrix_counts_adversary;
mod matrix_heads;
mod nests;
mod nests_adversary;
mod part_fields;
mod ratchet_adversary;
mod route_direct;
mod search_beam_adversary;
mod search_page;
mod search_page_adversary;
mod search_run;
mod search_score;
mod search_score_adversary;
mod search_simulate;
mod sides;
mod unread;
mod unread_adversary;

use serde_json::Value;
use std::ffi::{OsStr, OsString};
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn repo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .unwrap()
}

fn packs() -> Vec<PathBuf> {
    let mut packs: Vec<PathBuf> = std::fs::read_dir(repo().join("fixtures/packs"))
        .unwrap()
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.is_dir())
        .collect();
    packs.sort();
    packs
}

/// The manifest of a fixture pack, by the last component of its directory: a copy keeps it.
fn manifest_of(dir: &Path) -> PathBuf {
    let name = dir.file_name().unwrap().to_string_lossy();
    repo().join(format!("fixtures/manifests/{name}.yaml"))
}

/// `--manifest <the fixture's manifest> --pack <dir>`.
fn pack_args(dir: &Path) -> Vec<OsString> {
    vec![
        "--manifest".into(),
        manifest_of(dir).into(),
        "--pack".into(),
        dir.into(),
    ]
}

fn metaspec<S: AsRef<OsStr>>(args: &[S]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_metaspec"))
        .args(args)
        .output()
        .expect("metaspec starts")
}

/// `metaspec <head> --manifest … --pack <dir> <tail>`.
fn on_pack(head: &[&str], dir: &Path, tail: &[&str]) -> Output {
    let mut args: Vec<OsString> = head.iter().map(OsString::from).collect();
    args.extend(pack_args(dir));
    args.extend(tail.iter().map(OsString::from));
    metaspec(&args)
}

fn schema_errors(value: &Value) -> Vec<String> {
    let text =
        std::fs::read_to_string(repo().join("schema/metaspec-pack-check-1.schema.json")).unwrap();
    let schema: Value = serde_json::from_str(&text).unwrap();
    let validator = jsonschema::validator_for(&schema).unwrap();
    validator
        .iter_errors(value)
        .map(|e| format!("{}: {e}", e.instance_path()))
        .collect()
}

#[test]
fn pack_check_json_follows_the_schema_and_exits_0_for_every_fixture_pack() {
    for dir in packs() {
        let out = on_pack(&["pack", "check"], &dir, &["--json"]);
        assert_eq!(
            out.status.code(),
            Some(0),
            "{}",
            String::from_utf8_lossy(&out.stdout)
        );
        let report: Value = serde_json::from_slice(&out.stdout).unwrap();
        assert_eq!(schema_errors(&report), Vec::<String>::new());
        let name = dir.file_name().unwrap().to_string_lossy().into_owned();
        let want: Value = serde_json::from_str(
            &std::fs::read_to_string(repo().join(format!("fixtures/expected/{name}.json")))
                .unwrap(),
        )
        .unwrap();
        assert_eq!(report["counts"], want["counts"], "{name}");
        assert_eq!(
            report.pointer("/tool/verbs"),
            Some(&serde_json::json!(["check"])),
            "{name}"
        );
    }
}

#[test]
fn pack_check_text_names_the_counts() {
    let dir = &packs()[0];
    let out = on_pack(&["pack", "check"], dir, &[]);
    assert_eq!(out.status.code(), Some(0));
    let text = String::from_utf8(out.stdout).unwrap();
    assert!(text.lines().any(|l| l.starts_with("blocks: ")), "{text}");
    assert!(text.lines().any(|l| l.starts_with("kpis: ")), "{text}");
    assert!(text.lines().any(|l| l.starts_with("documents: ")), "{text}");
    assert!(text.ends_with("loaded: 0 errors, 0 warnings\n"), "{text}");
}

#[test]
fn a_refused_pack_exits_1_with_a_report_that_follows_the_schema() {
    let scratch = scratch("refused");
    let manifest = scratch.join("leaving.yaml");
    std::fs::write(
        &manifest,
        "format: metaspec-pack/1\npack: leaving\ntitle: Leaving\nvisibility: public\nblocks: { path: ../outside }\n",
    )
    .unwrap();
    let dir = &packs()[0];
    let out = metaspec(&[
        OsStr::new("pack"),
        "check".as_ref(),
        "--manifest".as_ref(),
        manifest.as_os_str(),
        "--pack".as_ref(),
        dir.as_os_str(),
        "--json".as_ref(),
    ]);
    assert_eq!(out.status.code(), Some(1));
    let report: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(report["valid"], Value::Bool(false));
    assert_eq!(schema_errors(&report), Vec::<String>::new());
}

#[test]
fn bad_usage_exits_2() {
    let dir = &packs()[0];
    let cases: Vec<Vec<OsString>> = vec![
        vec!["pack".into(), "check".into()],
        vec!["pack".into(), "check".into(), "--pack".into(), dir.into()],
        vec![
            "pack".into(),
            "check".into(),
            "--manifest".into(),
            manifest_of(dir).into(),
        ],
    ];
    for args in cases {
        assert_eq!(metaspec(&args).status.code(), Some(2), "{args:?}");
    }
    let mut both = pack_args(dir);
    both.insert(0, "a-name".into());
    both.insert(0, "check".into());
    both.insert(0, "pack".into());
    assert_eq!(
        metaspec(&both).status.code(),
        Some(2),
        "a name and a manifest"
    );
}

#[test]
fn a_pack_is_named_by_a_known_name_and_an_unknown_name_is_bad_usage() {
    let out = metaspec(&["pack", "known"]);
    assert_eq!(out.status.code(), Some(0));
    let known: Vec<String> = String::from_utf8(out.stdout)
        .unwrap()
        .lines()
        .map(String::from)
        .collect();
    let mut files: Vec<String> = std::fs::read_dir(repo().join("packs"))
        .unwrap()
        .flatten()
        .filter_map(|e| {
            e.file_name()
                .to_string_lossy()
                .strip_suffix(".yaml")
                .map(String::from)
        })
        .collect();
    files.sort();
    assert_eq!(known, files);

    let dir = &packs()[0];
    let out = metaspec(&[
        OsStr::new("pack"),
        "check".as_ref(),
        "no-such-pack".as_ref(),
        "--pack".as_ref(),
        dir.as_os_str(),
    ]);
    assert_eq!(out.status.code(), Some(2));
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(stderr.contains("knows no pack no-such-pack"), "{stderr}");
    assert!(
        known.iter().all(|k| stderr.contains(k.as_str())),
        "{stderr}"
    );

    // A known name reads the manifest under packs/, here against a fixture's directory, which
    // that manifest does not describe: metaspec reports with that manifest and says so.
    let out = metaspec(&[
        OsStr::new("pack"),
        "check".as_ref(),
        known[0].as_ref(),
        "--pack".as_ref(),
        dir.as_os_str(),
        "--json".as_ref(),
    ]);
    let report: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(schema_errors(&report), Vec::<String>::new());
    assert!(
        report["pack"] == known[0].as_str() || report["valid"] == false,
        "{report}"
    );
    assert!(
        !report["errors"].as_array().unwrap().is_empty()
            || !report["warnings"].as_array().unwrap().is_empty(),
        "{report}"
    );
}

#[test]
fn extends_resolves_a_known_pack_or_a_given_manifest() {
    let dirs = packs();
    let (base, dir) = (&dirs[0], &dirs[1]);
    let base_name = base.file_name().unwrap().to_string_lossy().into_owned();
    let scratch = scratch("extends").join(dir.file_name().unwrap());
    std::fs::create_dir_all(&scratch).unwrap();
    let text = std::fs::read_to_string(manifest_of(dir)).unwrap();
    let manifest = scratch.join("extending.yaml");
    std::fs::write(&manifest, format!("{text}extends: {base_name}\n")).unwrap();
    let check = |extends: Option<&Path>| {
        let mut args: Vec<OsString> = vec![
            "pack".into(),
            "check".into(),
            "--manifest".into(),
            manifest.clone().into(),
            "--pack".into(),
            dir.into(),
            "--json".into(),
        ];
        if let Some(path) = extends {
            args.push("--extends".into());
            args.push(path.into());
        }
        let out = metaspec(&args);
        assert_eq!(out.status.code(), Some(0));
        let report: Value = serde_json::from_slice(&out.stdout).unwrap();
        assert_eq!(report["extends"], Value::from(base_name.as_str()));
        report["warnings"]
            .as_array()
            .unwrap()
            .iter()
            .map(|w| w["code"].as_str().unwrap().to_string())
            .collect::<Vec<_>>()
    };
    assert_eq!(check(None), vec!["extends_not_found"]);
    assert_eq!(check(Some(&manifest_of(base))), Vec::<String>::new());
    assert_eq!(check(Some(&manifest_of(dir))), vec!["extends_other_pack"]);
}

#[test]
fn pack_words_prints_every_kind() {
    for dir in packs() {
        let out = on_pack(&["pack", "words"], &dir, &[]);
        assert_eq!(out.status.code(), Some(0));
        let text = String::from_utf8(out.stdout).unwrap();
        for kind in ["block", "layer", "link", "kpi_id", "rule"] {
            assert!(
                text.lines().any(|l| l.split(' ').next() == Some(kind)),
                "{}: no {kind}",
                dir.display()
            );
        }
        assert!(text.lines().all(|l| l.split(' ').count() == 2));
    }
}

// --- trust and render ---

/// A scratch directory under the target directory, empty.
fn scratch(name: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("metaspec-cli")
        .join(name);
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

/// Runs metaspec with `state` as XDG_STATE_HOME.
fn metaspec_with(state: &Path, args: &[OsString]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_metaspec"))
        .env("XDG_STATE_HOME", state)
        .args(args)
        .output()
        .expect("metaspec starts")
}

/// `metaspec render --manifest <manifest> --pack <pack> --out <out> <extra>`.
fn render_with(state: &Path, pack: &Path, manifest: &Path, out: &Path, extra: &[&str]) -> Output {
    let mut args: Vec<OsString> = vec![
        "render".into(),
        "--manifest".into(),
        manifest.into(),
        "--pack".into(),
        pack.into(),
        "--out".into(),
        out.into(),
    ];
    args.extend(extra.iter().map(OsString::from));
    metaspec_with(state, &args)
}

fn render(state: &Path, pack: &Path, out: &Path, extra: &[&str]) -> Output {
    render_with(state, pack, &manifest_of(pack), out, extra)
}

fn trust_with(state: &Path, pack: &Path, manifest: &Path) -> Output {
    metaspec_with(
        state,
        &[
            "trust".into(),
            "--manifest".into(),
            manifest.into(),
            "--pack".into(),
            pack.into(),
        ],
    )
}

fn trust(state: &Path, pack: &Path) -> Output {
    trust_with(state, pack, &manifest_of(pack))
}

/// The JSON a page carries in its data element.
fn page_data(html: &str) -> Value {
    let start = "<script type=\"application/json\" id=\"metaspec-data\">";
    let from = html.find(start).expect("a data element") + start.len();
    let to = from + html[from..].find("</script>").unwrap();
    serde_json::from_str(&html[from..to]).expect("the data is JSON")
}

fn schema(file: &str, value: &Value) -> Vec<String> {
    let text = std::fs::read_to_string(repo().join("schema").join(file)).unwrap();
    let schema: Value = serde_json::from_str(&text).unwrap();
    let validator = jsonschema::validator_for(&schema).unwrap();
    validator
        .iter_errors(value)
        .map(|e| format!("{}: {e}", e.instance_path()))
        .collect()
}

/// Every file under `dir`, relative, sorted; none when `dir` does not exist (the expected
/// directory of a fixture pack before its first bless).
fn files(dir: &Path) -> Vec<String> {
    if !dir.is_dir() {
        return Vec::new();
    }
    fn walk(root: &Path, dir: &Path, out: &mut Vec<String>) {
        for entry in std::fs::read_dir(dir).unwrap().flatten() {
            let path = entry.path();
            if path.is_dir() {
                walk(root, &path, out);
            } else {
                out.push(
                    path.strip_prefix(root)
                        .unwrap()
                        .to_string_lossy()
                        .into_owned(),
                );
            }
        }
    }
    let mut out = Vec::new();
    walk(dir, dir, &mut out);
    out.sort();
    out
}

#[test]
fn render_of_a_trusted_fixture_pack_writes_the_committed_pages() {
    for dir in packs() {
        let name = dir.file_name().unwrap().to_string_lossy().into_owned();
        let state = scratch(&format!("state-{name}"));
        let out = scratch(&format!("pages-{name}"));
        assert_eq!(trust(&state, &dir).status.code(), Some(0), "{name}");
        let run = render(&state, &dir, &out, &[]);
        assert_eq!(
            run.status.code(),
            Some(0),
            "{name}: {}",
            String::from_utf8_lossy(&run.stderr)
        );
        let expected = repo().join(format!("fixtures/expected/{name}/pages"));
        let bless = std::env::var("METASPEC_BLESS").as_deref() == Ok("1");
        if bless {
            for rel in files(&expected) {
                if rel != QUALITY_PAGE {
                    std::fs::remove_file(expected.join(rel)).unwrap();
                }
            }
        }
        let got = files(&out);
        assert!(
            !got.iter().any(|rel| rel == QUALITY_PAGE),
            "{name}: no quality page without a report"
        );
        let index = std::fs::read_to_string(out.join("index.html")).unwrap();
        assert!(
            !index.contains(QUALITY_PAGE),
            "{name}: the index links the quality page only when a report is given"
        );
        for rel in &got {
            let text = std::fs::read_to_string(out.join(rel)).unwrap();
            assert!(
                !text.contains(&*repo().to_string_lossy()),
                "{name} {rel}: a path of this machine"
            );
            assert!(
                !text.contains("<link") && !text.contains("src=\""),
                "{name} {rel}: self-contained"
            );
            if bless {
                let path = expected.join(rel);
                std::fs::create_dir_all(path.parent().unwrap()).unwrap();
                std::fs::write(&path, &text).unwrap();
            } else {
                let want = std::fs::read_to_string(expected.join(rel))
                    .unwrap_or_else(|e| panic!("{name} {rel}: {e} (METASPEC_BLESS=1 writes it)"));
                assert!(
                    want == text,
                    "{name} {rel} differs from the committed page (METASPEC_BLESS=1 rewrites it)"
                );
            }
        }
        let want: Vec<String> = files(&expected)
            .into_iter()
            .filter(|rel| rel != QUALITY_PAGE)
            .collect();
        assert_eq!(got, want, "{name}: the same files");
    }
}

/// The page `render --quality` writes beside index.html; its golden is
/// `fixtures/expected/<pack>/pages/quality.html`.
const QUALITY_PAGE: &str = "quality.html";

#[test]
fn every_page_carries_its_data_with_each_finding_drawn_where_its_subject_is() {
    let mut drawn = 0;
    let mut link_findings = 0;
    for dir in packs() {
        let name = dir.file_name().unwrap().to_string_lossy().into_owned();
        let state = scratch(&format!("data-state-{name}"));
        let out = scratch(&format!("data-pages-{name}"));
        trust(&state, &dir);
        let run = render(&state, &dir, &out, &[]);
        let stdout = String::from_utf8_lossy(&run.stdout).into_owned();
        let pages: Vec<String> = files(&out)
            .into_iter()
            .filter(|f| f != "index.html")
            .collect();
        // A document page is `<class>/<stem>.html`; its focus pages are below `<class>/<stem>/`
        // and carry their data too (story:focus-pages).
        let documents = pages.iter().filter(|f| f.matches('/').count() == 1).count();
        assert!(
            stdout.contains(&format!("render: {documents} page(s)")),
            "{stdout}"
        );
        for rel in pages {
            let data = page_data(&std::fs::read_to_string(out.join(&rel)).unwrap());
            assert_eq!(
                schema("metaspec-document-1.schema.json", &data),
                Vec::<String>::new(),
                "{rel}"
            );
            assert_eq!(
                schema("metaspec-graph-1.schema.json", &data["graph"]),
                Vec::<String>::new()
            );
            assert_eq!(
                schema("metaspec-findings-1.schema.json", &data["check"]["result"]),
                Vec::<String>::new()
            );
            for scene in data["scenes"].as_array().unwrap() {
                assert_eq!(
                    schema("metaspec-scene-1.schema.json", scene),
                    Vec::<String>::new(),
                    "{rel}"
                );
            }
            assert_eq!(data["check"]["state"], "ran", "{rel}");
            for f in data["findings"].as_array().unwrap() {
                let subject = f["subject"].as_str().unwrap();
                let views = f["drawn_in"].as_array().unwrap();
                if subject == "document" {
                    assert!(views.is_empty());
                } else {
                    assert!(!views.is_empty(), "{rel}: {subject} is drawn");
                    drawn += 1;
                }
                if subject.starts_with("link:") {
                    link_findings += 1;
                }
            }
        }
    }
    assert!(drawn >= 4 && link_findings >= 2, "{drawn} {link_findings}");
}

#[test]
fn an_untrusted_pack_is_drawn_without_running_its_tool() {
    let dir = &packs()[0];
    let state = scratch("untrusted-state");
    let out = scratch("untrusted-pages");
    let run = render(&state, dir, &out, &[]);
    assert_eq!(run.status.code(), Some(0));
    let stdout = String::from_utf8_lossy(&run.stdout);
    assert!(
        stdout
            .lines()
            .filter(|l| !l.starts_with("render:"))
            .all(|l| l.contains("check not_trusted")),
        "{stdout}"
    );
    for rel in files(&out).iter().filter(|f| *f != "index.html") {
        let data = page_data(&std::fs::read_to_string(out.join(rel)).unwrap());
        assert_eq!(data["check"]["state"], "not_trusted");
        assert_eq!(data["findings"], serde_json::json!([]));
    }
}

/// A copy of the first fixture pack, under its own name, and a manifest beside it (outside
/// the pack) whose `tool` section is `tool`.
fn with_tool(name: &str, tool: &str) -> (PathBuf, PathBuf) {
    let fixture = &packs()[0];
    let root = scratch(name);
    let dir = root.join(fixture.file_name().unwrap());
    copy(fixture, &dir);
    let text = std::fs::read_to_string(manifest_of(fixture)).unwrap();
    let start = text.find("tool:").unwrap();
    let end = start + text[start..].find("\n\n").unwrap_or(text.len() - start);
    let manifest = root.join("manifest.yaml");
    std::fs::write(
        &manifest,
        format!("{}{tool}{}", &text[..start], &text[end..]),
    )
    .unwrap();
    (dir, manifest)
}

#[test]
fn a_check_over_the_deadline_is_killed_and_the_page_says_so() {
    let (dir, manifest) = with_tool(
        "slow-pack",
        "tool:\n  run: [sh, slow.sh]\n  verbs:\n    check: {}",
    );
    std::fs::write(dir.join("slow.sh"), "#!/bin/sh\nsleep 30\n").unwrap();
    let state = scratch("slow-state");
    let out = scratch("slow-pages");
    assert_eq!(trust_with(&state, &dir, &manifest).status.code(), Some(0));
    let begin = std::time::Instant::now();
    let run = render_with(&state, &dir, &manifest, &out, &["--deadline", "0.2"]);
    assert_eq!(
        run.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&run.stderr)
    );
    assert!(begin.elapsed().as_secs() < 20, "{:?}", begin.elapsed());
    let pages: Vec<String> = files(&out)
        .into_iter()
        .filter(|f| f != "index.html")
        .collect();
    assert!(!pages.is_empty());
    for rel in pages {
        let html = std::fs::read_to_string(out.join(&rel)).unwrap();
        assert_eq!(page_data(&html)["check"]["state"], "timed_out", "{rel}");
        assert!(html.contains("ran over its deadline"), "{rel}");
    }
}

#[test]
fn trust_refuses_a_manifest_without_a_tool_and_render_refuses_bad_usage() {
    let (dir, manifest) = with_tool("toolless-pack", "");
    let state = scratch("toolless-state");
    assert_eq!(trust_with(&state, &dir, &manifest).status.code(), Some(1));
    let out = scratch("toolless-pages");
    assert_eq!(
        render_with(&state, &dir, &manifest, &out, &["--deadline", "0"])
            .status
            .code(),
        Some(2)
    );
    let run = render_with(&state, &dir, &manifest, &out, &[]);
    assert_eq!(run.status.code(), Some(0));
    assert!(String::from_utf8_lossy(&run.stdout).contains("check no_tool"));
}

#[test]
fn a_tool_without_the_verb_check_is_drawn_without_a_check() {
    let (dir, manifest) = with_tool("verbless-pack", "tool:\n  run: [sh, absent.sh]");
    let state = scratch("verbless-state");
    assert_eq!(trust_with(&state, &dir, &manifest).status.code(), Some(0));
    let out = scratch("verbless-pages");
    let run = render_with(&state, &dir, &manifest, &out, &[]);
    assert_eq!(run.status.code(), Some(0));
    assert!(String::from_utf8_lossy(&run.stdout).contains("check no_check"));
}

// --- docs build ---

/// `<manifest of the fixture>=<dir>`, a pack of a site of several packs.
fn site_pack(dir: &Path) -> OsString {
    let mut spec = OsString::from(manifest_of(dir));
    spec.push("=");
    spec.push(dir);
    spec
}

/// `metaspec docs build --pack <manifest>=<dir> ... --out <out> <extra>`: one site over the packs.
fn docs(state: &Path, packs: &[PathBuf], out: &Path, extra: &[&str]) -> Output {
    let mut args: Vec<OsString> = vec!["docs".into(), "build".into()];
    for dir in packs {
        args.push("--pack".into());
        args.push(site_pack(dir));
    }
    args.push("--out".into());
    args.push(out.into());
    args.extend(extra.iter().map(OsString::from));
    metaspec_with(state, &args)
}

/// Trusts every fixture pack in a state directory of its own.
fn trusted_state(name: &str) -> PathBuf {
    let state = scratch(&format!("docs-state-{name}"));
    for dir in packs() {
        assert_eq!(trust(&state, &dir).status.code(), Some(0), "{name}");
    }
    state
}

/// Builds the site of both trusted fixture packs into a scratch directory.
fn site_of(name: &str) -> PathBuf {
    let state = trusted_state(name);
    let out = scratch(&format!("docs-{name}"));
    let run = docs(&state, &packs(), &out, &[]);
    assert_eq!(
        run.status.code(),
        Some(0),
        "{name}: {}",
        String::from_utf8_lossy(&run.stderr)
    );
    out
}

fn committed_site() -> PathBuf {
    repo().join("fixtures/expected/site")
}

/// `--result fixtures/expected/search/<pack>.json` for each of the packs with a recorded search
/// result, as task check:docs gives them to the build of the committed site.
fn recorded_results(packs: &[PathBuf]) -> Vec<OsString> {
    let mut args = Vec::new();
    for dir in packs {
        let name = dir.file_name().unwrap().to_string_lossy().into_owned();
        let result = repo().join(format!("fixtures/expected/search/{name}.json"));
        if result.is_file() {
            args.push(OsString::from("--result"));
            args.push(result.into_os_string());
        }
    }
    args
}

#[test]
fn docs_build_of_both_trusted_fixture_packs_writes_the_committed_site() {
    let state = trusted_state("both");
    let out = scratch("docs-both");
    let results: Vec<String> = recorded_results(&packs())
        .into_iter()
        .map(|a| a.to_string_lossy().into_owned())
        .collect();
    let extra: Vec<&str> = results.iter().map(String::as_str).collect();
    let run = docs(&state, &packs(), &out, &extra);
    assert_eq!(
        run.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&run.stderr)
    );
    let expected = committed_site();
    let bless = std::env::var("METASPEC_BLESS").as_deref() == Ok("1");
    if bless {
        let _ = std::fs::remove_dir_all(&expected);
    }
    let got = files(&out);
    for rel in &got {
        let text = std::fs::read_to_string(out.join(rel)).unwrap();
        assert!(
            !text.contains(&*repo().to_string_lossy()),
            "{rel}: a path of this machine"
        );
        if bless {
            let path = expected.join(rel);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(&path, &text).unwrap();
        } else {
            let want = std::fs::read_to_string(expected.join(rel))
                .unwrap_or_else(|e| panic!("{rel}: {e} (METASPEC_BLESS=1 writes it)"));
            assert!(
                want == text,
                "{rel} differs from the committed site (METASPEC_BLESS=1 rewrites it)"
            );
        }
    }
    assert_eq!(got, files(&expected), "the same files");
}

#[test]
fn the_one_pack_form_writes_that_pack_as_the_site_of_two_packs_holds_it() {
    let dir = &packs()[0];
    let name = dir.file_name().unwrap().to_string_lossy().into_owned();
    let state = trusted_state("one");
    let out = scratch("docs-one");
    let mut args: Vec<OsString> = vec!["docs".into(), "build".into()];
    args.extend(pack_args(dir));
    args.extend(["--out".into(), out.clone().into_os_string()]);
    args.extend(recorded_results(std::slice::from_ref(dir)));
    let run = metaspec_with(&state, &args);
    assert_eq!(
        run.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&run.stderr)
    );
    let mine = files(&out.join(&name));
    assert_eq!(mine, files(&committed_site().join(&name)), "{name}");
    for rel in &mine {
        assert_eq!(
            std::fs::read(out.join(&name).join(rel)).unwrap(),
            std::fs::read(committed_site().join(&name).join(rel)).unwrap(),
            "{name} {rel}"
        );
    }
    let index: Value =
        serde_json::from_str(&std::fs::read_to_string(out.join("index.json")).unwrap()).unwrap();
    assert_eq!(index["packs"].as_array().unwrap().len(), 1);
    assert_eq!(index["packs"][0]["pack"], name.as_str());
}

#[test]
fn every_page_the_index_and_each_pack_site_follow_their_schemas_and_the_counts_of_the_pack() {
    let root = committed_site();
    let index: Value =
        serde_json::from_str(&std::fs::read_to_string(root.join("index.json")).unwrap()).unwrap();
    assert_eq!(
        schema("metaspec-index-1.schema.json", &index),
        Vec::<String>::new(),
        "index.json"
    );
    assert_eq!(index["title"], "metaspec");
    let landing = std::fs::read_to_string(root.join("_index/index.mdx")).unwrap();
    let entries = index["packs"].as_array().unwrap();
    assert_eq!(entries.len(), packs().len(), "one entry per fixture pack");
    for dir in packs() {
        let name = dir.file_name().unwrap().to_string_lossy().into_owned();
        let pack_root = root.join(&name);
        let site: Value =
            serde_json::from_str(&std::fs::read_to_string(pack_root.join("site.json")).unwrap())
                .unwrap();
        assert_eq!(
            schema("metaspec-site-1.schema.json", &site),
            Vec::<String>::new(),
            "{name}"
        );
        let entry = entries
            .iter()
            .find(|e| e["pack"] == name.as_str())
            .unwrap_or_else(|| panic!("{name} in index.json"));
        assert_eq!(entry["counts"], site["counts"], "{name}: counts");
        assert_eq!(entry["route"], format!("/{name}"), "{name}");
        assert!(
            landing.contains(&format!("]({})", entry["route"].as_str().unwrap())),
            "{name}: / links the pack"
        );
        for page in site["pages"].as_array().unwrap() {
            let slug = page["slug"].as_str().unwrap();
            assert!(
                slug == format!("/{name}") || slug.starts_with(&format!("/{name}/")),
                "{name}: {slug} is below /{name}"
            );
        }
        let mut kinds: std::collections::BTreeMap<String, usize> = Default::default();
        let mut pages = 0;
        for rel in files(&pack_root.join("pages")) {
            let page: Value = serde_json::from_str(
                &std::fs::read_to_string(pack_root.join("pages").join(&rel)).unwrap(),
            )
            .unwrap();
            assert_eq!(
                schema("metaspec-page-1.schema.json", &page),
                Vec::<String>::new(),
                "{name} {rel}"
            );
            let id = rel.trim_end_matches(".json");
            assert_eq!(page["id"], id, "{name} {rel}");
            assert!(
                pack_root.join("docs").join(format!("{id}.mdx")).is_file(),
                "{name} {id}.mdx"
            );
            *kinds
                .entry(page["kind"].as_str().unwrap().to_string())
                .or_default() += 1;
            pages += 1;
        }
        let report = on_pack(&["pack", "check"], &dir, &["--json"]);
        let report: Value = serde_json::from_slice(&report.stdout).unwrap();
        let counts = &report["counts"];
        let n = |k: &str| kinds.get(k).copied().unwrap_or(0) as u64;
        assert_eq!(
            n("block"),
            counts["blocks"].as_u64().unwrap(),
            "{name}: block pages"
        );
        assert_eq!(
            n("document") + n("record"),
            counts["documents"].as_u64().unwrap(),
            "{name}: document pages"
        );
        assert_eq!(
            n("class"),
            counts["document_classes"].as_u64().unwrap(),
            "{name}"
        );
        assert_eq!(site["counts"]["pages"].as_u64().unwrap(), pages, "{name}");
        let checked = &entry["check"];
        let sum = [
            "valid",
            "refused",
            "refused_as_expected",
            "broken_accepted",
            "not_checked",
        ]
        .iter()
        .map(|k| checked[k].as_u64().unwrap())
        .sum::<u64>();
        assert_eq!(
            sum,
            n("document"),
            "{name}: every drawn document is counted once"
        );
        let catalogue: Value = serde_json::from_str(
            &std::fs::read_to_string(pack_root.join("pages/kpis.json")).unwrap(),
        )
        .unwrap();
        assert_eq!(
            catalogue["data"]["catalogue"]["kpis"]
                .as_array()
                .unwrap()
                .len() as u64,
            counts["kpis"].as_u64().unwrap(),
            "{name}: KPI rows"
        );
    }
}

#[test]
fn an_untrusted_site_says_its_documents_are_not_checked() {
    let state = scratch("docs-state-untrusted");
    let out = scratch("docs-untrusted");
    let run = docs(&state, &packs(), &out, &[]);
    assert_eq!(run.status.code(), Some(0));
    let index: Value =
        serde_json::from_str(&std::fs::read_to_string(out.join("index.json")).unwrap()).unwrap();
    for entry in index["packs"].as_array().unwrap() {
        assert_eq!(entry["check"]["status"], "not checked", "{}", entry["pack"]);
        assert_eq!(entry["check"]["valid"], 0);
        assert_eq!(entry["check"]["refused"], 0);
    }
}

/// The stems of the documents of every class of a fixture's manifest marked `expect: invalid`,
/// its paths of the form `<dir>/*<suffix>` listed by hand.
fn broken_stems(dir: &Path) -> Vec<String> {
    let manifest: Value =
        serde_yaml_ng::from_str(&std::fs::read_to_string(manifest_of(dir)).unwrap()).unwrap();
    let mut stems = Vec::new();
    for class in manifest["documents"].as_array().unwrap() {
        if class["expect"] != "invalid" {
            continue;
        }
        for path in class["paths"].as_array().unwrap() {
            let path = path.as_str().unwrap();
            let (folder, suffix) = path
                .split_once("/*")
                .unwrap_or_else(|| panic!("{path}: a path of the form <dir>/*<suffix>"));
            for entry in std::fs::read_dir(dir.join(folder)).unwrap().flatten() {
                let file = entry.file_name().to_string_lossy().into_owned();
                if let Some(stem) = file.strip_suffix(suffix) {
                    stems.push(stem.trim_end_matches('.').to_string());
                }
            }
        }
    }
    stems.sort();
    stems
}

/// The check summary of the site of a copy of `fixture` whose recorded tool answers are those
/// `keep` keeps (the tool passes a document without one, as its header says).
fn summary_of_copy(name: &str, fixture: &Path, keep: impl Fn(&str) -> bool) -> Value {
    let manifest: Value =
        serde_yaml_ng::from_str(&std::fs::read_to_string(manifest_of(fixture)).unwrap()).unwrap();
    let program = manifest["tool"]["run"][0].as_str().unwrap();
    let root = scratch(name);
    let dir = root.join(fixture.file_name().unwrap());
    copy(fixture, &dir);
    let answers = dir.join(program).parent().unwrap().join("answers");
    for entry in std::fs::read_dir(&answers).unwrap().flatten() {
        let file = entry.file_name().to_string_lossy().into_owned();
        if !keep(file.trim_end_matches(".json")) {
            std::fs::remove_file(entry.path()).unwrap();
        }
    }
    let state = scratch(&format!("{name}-state"));
    assert_eq!(trust(&state, &dir).status.code(), Some(0), "{name}");
    let out = scratch(&format!("{name}-site"));
    let run = docs(&state, &[dir], &out, &[]);
    assert_eq!(
        run.status.code(),
        Some(0),
        "{name}: {}",
        String::from_utf8_lossy(&run.stderr)
    );
    let index: Value =
        serde_json::from_str(&std::fs::read_to_string(out.join("index.json")).unwrap()).unwrap();
    index["packs"][0]["check"].clone()
}

/// D417: the check summary of the site reads `expect: invalid`. A broken example the tool
/// refuses is refused as expected and leaves the pack `valid`; one it accepts is a finding,
/// `broken accepted`.
#[test]
fn the_site_summary_counts_a_refused_broken_example_as_expected_and_an_accepted_one_as_a_finding() {
    let fixture = packs()
        .into_iter()
        .find(|d| !broken_stems(d).is_empty())
        .expect("a fixture pack with a class marked expect: invalid");
    let broken = broken_stems(&fixture);
    let n = broken.len() as u64;
    let refused = summary_of_copy("docs-broken-refused", &fixture, |stem| {
        broken.iter().any(|b| b == stem)
    });
    assert_eq!(refused["status"], "valid", "{refused}");
    assert_eq!(refused["refused"], 0, "{refused}");
    assert_eq!(refused["refused_as_expected"], n, "{refused}");
    assert_eq!(refused["broken_accepted"], 0, "{refused}");
    let accepted = summary_of_copy("docs-broken-accepted", &fixture, |_| false);
    assert_eq!(accepted["status"], "broken accepted", "{accepted}");
    assert_eq!(accepted["refused"], 0, "{accepted}");
    assert_eq!(accepted["refused_as_expected"], 0, "{accepted}");
    assert_eq!(accepted["broken_accepted"], n, "{accepted}");
}

/// The text of the SVG of view `id` in a page `metaspec render` wrote.
fn svg_of_view<'a>(html: &'a str, id: &str) -> &'a str {
    let start = format!("<section class=\"view\" id=\"view-{id}\"");
    let from = html
        .find(&start)
        .unwrap_or_else(|| panic!("a section of the view {id}"));
    let to = from + html[from..].find("</section>").unwrap();
    &html[from..to]
}

#[test]
fn hub_page_draws_badges_with_their_marks_and_the_edges_view_without_a_script() {
    let mut badges = 0;
    let mut marked = 0;
    for dir in packs() {
        let name = dir.file_name().unwrap().to_string_lossy().into_owned();
        let state = scratch(&format!("hub-state-{name}"));
        let out = scratch(&format!("hub-pages-{name}"));
        trust(&state, &dir);
        assert_eq!(render(&state, &dir, &out, &[]).status.code(), Some(0));
        for rel in files(&out).into_iter().filter(|f| f != "index.html") {
            let html = std::fs::read_to_string(out.join(&rel)).unwrap();
            assert_eq!(
                html.matches("<script").count(),
                1,
                "{rel}: no script but the data element"
            );
            let data = page_data(&html);
            let scenes = data["scenes"].as_array().unwrap();
            for scene in scenes {
                let Some(list) = scene["badges"].as_array() else {
                    continue;
                };
                let id = scene["view"]["id"].as_str().unwrap();
                let edges_id = format!("{id}/edges");
                let edges = scenes
                    .iter()
                    .find(|s| s["view"]["id"] == edges_id.as_str())
                    .unwrap_or_else(|| panic!("{rel}: a scene {edges_id}"));
                assert!(edges.get("badges").is_none(), "{rel}: {edges_id} has none");
                assert!(
                    html.contains(&format!("<a href=\"#view-{edges_id}\">")),
                    "{rel}: the views list links {edges_id}"
                );
                let drawn = svg_of_view(&html, id);
                let as_edges = svg_of_view(&html, &edges_id);
                for b in list {
                    let link = b["id"].as_str().unwrap().replace('>', "&gt;");
                    assert!(
                        drawn.contains(&format!("class=\"hublink\" id=\"v-{id}-h"))
                            && drawn.contains(&format!("data-id=\"{link}\"")),
                        "{rel}: the badge {link} is drawn"
                    );
                    assert!(
                        as_edges.contains("class=\"edge")
                            && as_edges.contains(&format!("data-id=\"{link}\"")),
                        "{rel}: {edges_id} draws {link} as an edge"
                    );
                    for n in b["findings"].as_array().unwrap() {
                        assert!(
                            drawn.contains(&format!("href=\"#finding-{n}\"")),
                            "{rel}: the mark of finding {n} on the badge links its row"
                        );
                        let row = data["findings"]
                            .as_array()
                            .unwrap()
                            .iter()
                            .find(|f| f["n"] == *n)
                            .unwrap();
                        assert!(
                            row["drawn_in"].as_array().unwrap().iter().any(|v| v == id),
                            "{rel}: finding {n} is drawn in {id}"
                        );
                        marked += 1;
                    }
                    badges += 1;
                }
                assert!(
                    drawn.contains("drawn as a badge on its caller"),
                    "{rel}: the view says what a badge is"
                );
            }
        }
    }
    assert!(badges >= 3, "{badges} badges in the fixture pages");
    assert!(marked >= 1, "a finding on a badge");
}

/// The parts of a page's graph inside `region` through `in`.
fn parts_inside(graph: &Value, region: &str) -> Vec<String> {
    let parts = graph["parts"].as_array().unwrap();
    let holder = |id: &str| {
        parts
            .iter()
            .find(|p| p["id"] == id)
            .and_then(|p| p["inside"].as_str())
            .map(String::from)
    };
    let mut out = Vec::new();
    for p in parts {
        let id = p["id"].as_str().unwrap();
        let mut cur = holder(id);
        let mut steps = 0;
        while let Some(h) = cur {
            if h == region {
                out.push(id.to_string());
                break;
            }
            steps += 1;
            if steps > parts.len() {
                break;
            }
            cur = holder(&h);
        }
    }
    out
}

#[test]
fn region_page_holds_the_parts_of_each_collapsed_region_and_its_box_links_them() {
    let mut regions = 0;
    let mut rolled = 0;
    for dir in packs() {
        let name = dir.file_name().unwrap().to_string_lossy().into_owned();
        let state = scratch(&format!("region-state-{name}"));
        let out = scratch(&format!("region-pages-{name}"));
        trust(&state, &dir);
        assert_eq!(render(&state, &dir, &out, &[]).status.code(), Some(0));
        let site = committed_site().join(&name).join("pages");
        for rel in files(&out).into_iter().filter(|f| f != "index.html") {
            let html = std::fs::read_to_string(out.join(&rel)).unwrap();
            let data = page_data(&html);
            let scenes = data["scenes"].as_array().unwrap();
            let docs_page: Option<Value> =
                std::fs::read_to_string(site.join(rel.replace(".html", ".json")))
                    .ok()
                    .map(|t| serde_json::from_str(&t).unwrap());
            for scene in scenes {
                let id = scene["view"]["id"].as_str().unwrap();
                for e in scene["edges"].as_array().unwrap() {
                    let n = e["count"].as_u64().unwrap_or(1);
                    if n < 2 {
                        continue;
                    }
                    let label = e["label"].as_str().unwrap();
                    assert!(label.ends_with(&format!(" ×{n}")), "{rel}: {label}");
                    assert_eq!(
                        e["links"].as_array().map(Vec::len),
                        Some(n as usize),
                        "{rel}"
                    );
                    assert!(
                        svg_of_view(&html, id).contains(&format!(">{}</text>", label)),
                        "{rel}: the page draws {label}"
                    );
                    let in_site = docs_page.as_ref().is_some_and(|p| {
                        p["data"].as_object().unwrap().values().any(|d| {
                            d["view"]["id"] == id
                                && d["edges"]
                                    .as_array()
                                    .is_some_and(|es| es.iter().any(|x| x["label"] == label))
                        })
                    });
                    assert!(in_site, "{rel}: the docs site draws {label} in {id}");
                    rolled += 1;
                }
                for b in scene["boxes"].as_array().unwrap() {
                    let Some(c) = b.get("collapsed") else {
                        continue;
                    };
                    // A group's box is no region (group_fixture_view_page_holds_the_boxes).
                    if c.get("members").is_some() {
                        continue;
                    }
                    let region = b["id"].as_str().unwrap();
                    let drill = c["view"].as_str().unwrap();
                    assert_eq!(drill, format!("{id}/{region}"), "{rel}");
                    let inner = scenes
                        .iter()
                        .find(|s| s["view"]["id"] == drill)
                        .unwrap_or_else(|| panic!("{rel}: a scene {drill}"));
                    let drawn: Vec<&str> = inner["boxes"]
                        .as_array()
                        .unwrap()
                        .iter()
                        .map(|b| b["id"].as_str().unwrap())
                        .collect();
                    let parts = parts_inside(&data["graph"], region);
                    assert!(!parts.is_empty(), "{rel}: {region} holds parts");
                    assert_eq!(c["parts"].as_u64(), Some(parts.len() as u64), "{rel}");
                    for p in parts.iter().map(String::as_str).chain([region]) {
                        assert!(drawn.contains(&p), "{rel}: {drill} draws {p}");
                    }
                    assert!(
                        svg_of_view(&html, id).contains(&format!("<a href=\"#view-{drill}\">")),
                        "{rel}: the box of {region} links its view"
                    );
                    assert!(
                        svg_of_view(&html, drill).contains("<svg"),
                        "{rel}: the page draws {drill}"
                    );
                    assert!(
                        svg_of_view(&html, id).contains("drawn collapsed"),
                        "{rel}: the view says what a collapsed box is"
                    );
                    let docs_page = docs_page
                        .as_ref()
                        .unwrap_or_else(|| panic!("{rel}: a page of the committed site"));
                    let in_site = docs_page["data"]
                        .as_object()
                        .unwrap()
                        .values()
                        .any(|d| d["view"]["id"] == drill);
                    assert!(in_site, "{rel}: the docs site draws {drill}");
                    regions += 1;
                }
            }
        }
    }
    assert!(
        regions >= 2,
        "{regions} collapsed regions in the fixture pages"
    );
    assert!(
        rolled >= 1,
        "a fixture page rolls two links or more into one edge: {rolled}"
    );
}

/// The boxes of groups in a scene of a page: id, part count and members.
fn group_boxes(scene: &Value) -> Vec<(String, u64, Vec<String>)> {
    scene["boxes"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|b| {
            let c = b.get("collapsed")?;
            let members: Vec<String> = c
                .get("members")?
                .as_array()?
                .iter()
                .map(|m| m.as_str().unwrap().to_string())
                .collect();
            Some((
                b["id"].as_str().unwrap().to_string(),
                c["parts"].as_u64().unwrap(),
                members,
            ))
        })
        .collect()
}

#[test]
fn group_fixture_view_page_holds_the_boxes() {
    let dir = packs()
        .into_iter()
        .find(|d| d.ends_with("harbor"))
        .expect("the harbor fixture");
    let state = scratch("group-state");
    let out = scratch("group-pages");
    trust(&state, &dir);
    assert_eq!(render(&state, &dir, &out, &[]).status.code(), Some(0));
    let mut others = 0;
    let mut marina = false;
    for rel in files(&out).into_iter().filter(|f| f.starts_with("plan/")) {
        let html = std::fs::read_to_string(out.join(&rel)).unwrap();
        let data = page_data(&html);
        let scenes = data["scenes"].as_array().unwrap();
        if rel != "plan/marina.html" {
            for scene in scenes {
                assert!(
                    group_boxes(scene).is_empty(),
                    "{rel}: no group box in {}",
                    scene["view"]["id"]
                );
            }
            others += 1;
            continue;
        }
        let fleets = scenes
            .iter()
            .find(|s| s["view"]["id"] == "fleets")
            .expect("the view fleets");
        let mut got: Vec<(String, u64)> = group_boxes(fleets)
            .into_iter()
            .map(|(id, n, members)| {
                assert_eq!(members.len() as u64, n, "{id}");
                (id, n)
            })
            .collect();
        got.sort();
        // The blocks the view groups, from the manifest: no word of a pack in the code.
        let manifest: Value =
            serde_yaml_ng::from_str(&std::fs::read_to_string(manifest_of(&dir)).unwrap()).unwrap();
        let fleets_view = manifest["documents"][0]["views"]
            .as_array()
            .unwrap()
            .iter()
            .find(|v| v["id"] == "fleets")
            .expect("the view fleets in the manifest");
        let block = |n: usize| {
            fleets_view["collapse"]["groups"][n]["block"]
                .as_str()
                .unwrap()
                .to_string()
        };
        let (by_draught, whole) = (block(0), block(1));
        let mut want = vec![
            (whole, 3),
            (format!("{by_draught}=2m"), 3),
            (format!("{by_draught}=3m"), 2),
        ];
        want.sort();
        assert_eq!(got, want);
        let drawn = svg_of_view(&html, "fleets");
        for (id, _) in &got {
            // D68: a view id becomes an HTML id with `=` escaped as `~3d`.
            let key = id.replace('=', "~3d");
            assert!(
                drawn.contains(&format!("<a href=\"#view-fleets/{key}\">")),
                "the box {id} links its view"
            );
            assert!(
                svg_of_view(&html, &format!("fleets/{key}")).contains("<svg"),
                "the page draws fleets/{id}"
            );
        }
        assert!(
            drawn.contains("3 groups drawn as one box each"),
            "the view says what a group box is"
        );
        assert!(!drawn.contains("collapsed regions"), "no region in fleets");
        marina = true;
    }
    assert!(others >= 4, "{others} other harbor pages");
    assert!(marina, "the page of the document marina");
}

/// The tops of a scene's boxes drawn in no other box, per band: the band's title and the ids of
/// the boxes inside it.
fn band_boxes(scene: &Value) -> Vec<(String, Vec<String>)> {
    let boxes = scene["boxes"].as_array().unwrap();
    scene["rows"]
        .as_array()
        .unwrap()
        .iter()
        .map(|band| {
            let (y, h) = (band["y"].as_f64().unwrap(), band["h"].as_f64().unwrap());
            let ids = boxes
                .iter()
                .filter(|b| b.get("parent").is_none_or(Value::is_null))
                .filter(|b| {
                    let (by, bh) = (b["y"].as_f64().unwrap(), b["h"].as_f64().unwrap());
                    by >= y && by + bh <= y + h + 0.05
                })
                .map(|b| b["id"].as_str().unwrap().to_string())
                .collect();
            (band["title"].as_str().unwrap().to_string(), ids)
        })
        .collect()
}

#[test]
fn wrap_fixture_view_page_holds_the_rows() {
    let dir = packs()
        .into_iter()
        .find(|d| d.ends_with("harbor"))
        .expect("the harbor fixture");
    // The view and its family, from the manifest: no word of a pack in the code.
    let text = std::fs::read_to_string(manifest_of(&dir)).unwrap();
    let mut manifest: Value = serde_yaml_ng::from_str(&text).unwrap();
    let views = manifest["documents"][0]["views"].as_array().unwrap();
    let k = views
        .iter()
        .position(|v| v["id"] == "wrapped")
        .expect("the view wrapped in the manifest");
    assert_eq!(views[k]["layout"], "rows");
    assert_eq!(views[k]["rows"], "family");
    assert_eq!(views[k]["wrap"], 3);
    let families = manifest["presentation"]["families"].as_object().unwrap();

    let marina = |state: &Path, out: &Path, manifest: &Path| -> (String, Value) {
        assert_eq!(trust_with(state, &dir, manifest).status.code(), Some(0));
        let o = render_with(state, &dir, manifest, out, &[]);
        assert_eq!(o.status.code(), Some(0), "{o:?}");
        let html = std::fs::read_to_string(out.join("plan/marina.html")).unwrap();
        let data = page_data(&html);
        let scene = data["scenes"]
            .as_array()
            .unwrap()
            .iter()
            .find(|s| s["view"]["id"] == "wrapped")
            .expect("the view wrapped")
            .clone();
        (html, scene)
    };
    let (html, wrapped) = marina(
        &scratch("wrap-state"),
        &scratch("wrap-pages"),
        &manifest_of(&dir),
    );
    let bands = band_boxes(&wrapped);
    let cut: Vec<&(String, Vec<String>)> =
        bands.iter().filter(|(t, _)| t.ends_with("/3)")).collect();
    assert_eq!(cut.len(), 3, "{bands:?}");
    let family = cut[0].0.rsplit_once(" (").unwrap().0.to_string();
    assert!(families.contains_key(&family), "{family} is a family");
    let titles: Vec<&str> = cut.iter().map(|(t, _)| t.as_str()).collect();
    assert_eq!(
        titles,
        (1..=3)
            .map(|k| format!("{family} ({k}/3)"))
            .collect::<Vec<_>>()
    );
    let counts: Vec<usize> = cut.iter().map(|(_, ids)| ids.len()).collect();
    assert_eq!(counts, vec![3, 3, 2]);
    let drawn = svg_of_view(&html, "wrapped");
    assert_eq!(
        drawn.matches("<text class=\"band-title\"").count(),
        bands.len(),
        "one band-title text per row"
    );
    for t in &titles {
        assert_eq!(drawn.matches(&format!(">{t}</text>")).count(), 1, "{t}");
    }
    assert_eq!(
        drawn.matches(&format!(">{family} (")).count(),
        3,
        "three band titles of the family"
    );

    // The same view with `wrap` absent, from a copy of the manifest outside the tree.
    manifest["documents"][0]["views"][k]
        .as_object_mut()
        .unwrap()
        .remove("wrap");
    let plain_dir = scratch("wrap-plain");
    let plain_manifest = plain_dir.join("harbor.yaml");
    std::fs::write(
        &plain_manifest,
        serde_yaml_ng::to_string(&manifest).unwrap(),
    )
    .unwrap();
    let (_, plain) = marina(
        &plain_dir.join("state"),
        &plain_dir.join("pages"),
        &plain_manifest,
    );
    let plain_bands = band_boxes(&plain);
    let whole: Vec<&(String, Vec<String>)> =
        plain_bands.iter().filter(|(t, _)| *t == family).collect();
    assert_eq!(whole.len(), 1, "{plain_bands:?}");
    assert_eq!(whole[0].1.len(), 8, "one band of 8 boxes");
    let mut joined: Vec<String> = cut.iter().flat_map(|(_, ids)| ids.clone()).collect();
    let mut all = whole[0].1.clone();
    joined.sort();
    all.sort();
    assert_eq!(joined, all, "the rows hold the boxes of the band");
    assert!(
        plain_bands.iter().all(|(t, _)| !t.ends_with(')')),
        "no (k/m) title without wrap: {plain_bands:?}"
    );
    assert!(
        wrapped["width"].as_f64().unwrap() < plain["width"].as_f64().unwrap(),
        "{} narrower than {}",
        wrapped["width"],
        plain["width"]
    );
}

#[test]
fn hub_edges_view_svg_ids_stay_apart_from_a_declared_view_of_the_same_prefix() {
    let dir = packs()
        .into_iter()
        .find(|d| d.file_name().is_some_and(|n| n == "orchard"))
        .expect("the fixture pack orchard");
    let text = std::fs::read_to_string(manifest_of(&dir)).unwrap();
    let hubs = "        hubs: { in_degree: 3 }\n";
    assert!(text.contains(hubs), "the fixture view with hubs");
    let text = text.replacen(
        hubs,
        &format!("{hubs}      - id: work-edges\n        title: Work again\n        layout: rows\n"),
        1,
    );
    let work = scratch("hub-prefix-manifest");
    let manifest = work.join("orchard.yaml");
    std::fs::write(&manifest, text).unwrap();
    let state = scratch("hub-prefix-state");
    let out = scratch("hub-prefix-pages");
    let run = render_with(&state, &dir, &manifest, &out, &[]);
    assert_eq!(
        run.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&run.stderr)
    );
    let html = std::fs::read_to_string(out.join("layout/hillside.html")).unwrap();
    assert!(html.contains("id=\"view-work/edges\"") && html.contains("id=\"view-work-edges\""));
    for id in ["v-work-edges-arrow", "v-work-edges-t", "v-work-edges-d"] {
        assert_eq!(
            html.matches(&format!("id=\"{id}\"")).count(),
            1,
            "the SVG id {id} is one element of the page; the views work/edges and work-edges share it"
        );
    }
}

#[test]
fn hub_docs_sentence_takes_the_singular_for_one_and_the_plural_for_more() {
    use metaspec_docs::documents::hub_sentence;
    assert_eq!(
        hub_sentence(1, 1),
        "1 more link goes to 1 hub, drawn once; the link is a badge on its caller."
    );
    assert_eq!(
        hub_sentence(3, 1),
        "3 more links go to 1 hub, drawn once; each such link is a badge on its caller."
    );
    assert_eq!(
        hub_sentence(1, 2),
        "1 more link goes to 2 hubs, each hub drawn once; the link is a badge on its caller."
    );
    assert_eq!(
        hub_sentence(5, 2),
        "5 more links go to 2 hubs, each hub drawn once; each such link is a badge on its caller."
    );
}

#[test]
fn hub_docs_page_shows_a_view_and_its_edges_view_as_one_view_with_a_switch() {
    let root = committed_site();
    let mut switches = 0;
    for dir in packs() {
        let name = dir.file_name().unwrap().to_string_lossy().into_owned();
        for rel in files(&root.join(&name).join("pages")) {
            let page: Value = serde_json::from_str(
                &std::fs::read_to_string(root.join(&name).join("pages").join(&rel)).unwrap(),
            )
            .unwrap();
            let markdown = page["markdown"].as_str().unwrap_or_default();
            for (key, data) in page["data"].as_object().unwrap() {
                let Some(views) = data.get("views").and_then(Value::as_array) else {
                    continue;
                };
                if !views.iter().all(|v| v["format"] == "metaspec-scene/1") {
                    continue;
                }
                assert_eq!(views.len(), 2, "{rel} {key}");
                let id = views[0]["view"]["id"].as_str().unwrap();
                assert_eq!(views[1]["view"]["id"], format!("{id}/edges"), "{rel}");
                assert!(views[0]["badges"].as_array().is_some_and(|b| !b.is_empty()));
                assert!(views[1].get("badges").is_none());
                assert!(
                    markdown.contains(&format!("<GraphSwitch data={{page.data[\"{key}\"]}}")),
                    "{rel}: one component for both"
                );
                let title = views[1]["view"]["title"].as_str().unwrap();
                assert!(
                    !markdown.contains(&format!("## {title}\n")),
                    "{rel}: no section of its own for {title}"
                );
                assert!(
                    page["components"]
                        .as_array()
                        .unwrap()
                        .iter()
                        .any(|c| c == "GraphSwitch")
                );
                switches += 1;
            }
        }
    }
    assert!(switches >= 1, "a fixture page with a switch");
}

#[test]
fn exclude_is_named_on_the_page_of_its_class() {
    let dir = &packs()[0];
    let mut manifest: serde_yaml_ng::Value =
        serde_yaml_ng::from_str(&std::fs::read_to_string(manifest_of(dir)).unwrap()).unwrap();
    let class = &mut manifest["documents"][0];
    let name = class["class"].as_str().unwrap().to_string();
    let glob = class["paths"][0].as_str().unwrap().to_string();
    let (folder, _) = glob.rsplit_once('/').unwrap();
    let side = format!("{folder}/*.side.yaml");
    class.as_mapping_mut().unwrap().insert(
        "exclude".into(),
        serde_yaml_ng::Value::Sequence(vec![side.clone().into()]),
    );
    let work = scratch("docs-exclude");
    let file = work.join("manifest.yaml");
    std::fs::write(&file, serde_yaml_ng::to_string(&manifest).unwrap()).unwrap();
    let out = work.join("site");
    let run = metaspec_with(
        &work.join("state"),
        &[
            "docs".into(),
            "build".into(),
            "--manifest".into(),
            file.into(),
            "--pack".into(),
            dir.into(),
            "--out".into(),
            out.clone().into(),
        ],
    );
    assert_eq!(
        run.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&run.stderr)
    );
    let pack = dir.file_name().unwrap().to_string_lossy();
    let page = std::fs::read_to_string(out.join(&*pack).join("docs").join(&name).join("index.mdx"))
        .unwrap();
    assert!(
        page.contains(&format!("read from `{glob}` except `{side}`.")),
        "{page}"
    );
}

#[test]
fn formats_are_named_on_the_page_of_its_class() {
    let dir = &packs()[0];
    let mut manifest: serde_yaml_ng::Value =
        serde_yaml_ng::from_str(&std::fs::read_to_string(manifest_of(dir)).unwrap()).unwrap();
    let class = &mut manifest["documents"][0];
    let name = class["class"].as_str().unwrap().to_string();
    let glob = class["paths"][0].as_str().unwrap().to_string();
    let first = std::fs::read_dir(dir.join(glob.rsplit_once('/').unwrap().0))
        .unwrap()
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|x| x == "yaml"))
        .min()
        .unwrap();
    let doc: serde_yaml_ng::Value =
        serde_yaml_ng::from_str(&std::fs::read_to_string(first).unwrap()).unwrap();
    let own = doc["format"].as_str().unwrap().to_string();
    class.as_mapping_mut().unwrap().insert(
        "formats".into(),
        serde_yaml_ng::Value::Sequence(vec![own.clone().into(), "invented-retired/1".into()]),
    );
    let work = scratch("docs-formats");
    let file = work.join("manifest.yaml");
    std::fs::write(&file, serde_yaml_ng::to_string(&manifest).unwrap()).unwrap();
    let out = work.join("site");
    let run = metaspec_with(
        &work.join("state"),
        &[
            "docs".into(),
            "build".into(),
            "--manifest".into(),
            file.into(),
            "--pack".into(),
            dir.into(),
            "--out".into(),
            out.clone().into(),
        ],
    );
    assert_eq!(
        run.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&run.stderr)
    );
    let pack = dir.file_name().unwrap().to_string_lossy();
    let page = std::fs::read_to_string(out.join(&*pack).join("docs").join(&name).join("index.mdx"))
        .unwrap();
    assert!(
        page.contains(&format!(
            "read from `{glob}`, those whose `format` is one of `{own}`, `invented-retired/1` or absent."
        )),
        "{page}"
    );
}

#[test]
fn docs_build_refuses_bad_pack_arguments_and_two_packs_of_one_name_with_2() {
    let state = scratch("docs-state-bad-pack-arguments");
    let out = scratch("docs-bad-pack-arguments");
    let dir = &packs()[0];
    let plain: Vec<OsString> = vec![
        "docs".into(),
        "build".into(),
        "--pack".into(),
        dir.into(),
        "--out".into(),
        out.clone().into(),
    ];
    let run = metaspec_with(&state, &plain);
    assert_eq!(run.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&run.stderr).contains("NAME=DIR"));
    let mut two: Vec<OsString> = vec!["docs".into(), "build".into()];
    two.extend(pack_args(dir));
    two.extend([
        "--pack".into(),
        dir.into(),
        "--out".into(),
        out.clone().into(),
    ]);
    assert_eq!(metaspec_with(&state, &two).status.code(), Some(2));
    let run = docs(&state, &[dir.clone(), dir.clone()], &out, &[]);
    assert_eq!(run.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&run.stderr).contains("two packs are named"));
    assert!(files(&out).is_empty(), "nothing written");
}

#[test]
fn docs_build_check_names_changed_missing_and_foreign_files_and_exits_1() {
    let name = packs()[0]
        .file_name()
        .unwrap()
        .to_string_lossy()
        .into_owned();
    let out = site_of("check");
    let state = trusted_state("check-again");
    let equal = docs(&state, &packs(), &out, &["--check"]);
    assert_eq!(equal.status.code(), Some(0));
    let again = docs(&state, &packs(), &out, &[]);
    assert!(String::from_utf8_lossy(&again.stdout).contains("0 written, 0 removed"));
    std::fs::write(out.join(&name).join("rules.json.extra"), "x").unwrap();
    std::fs::write(out.join(&name).join("site.json"), "{}").unwrap();
    std::fs::remove_file(out.join("palette.css")).unwrap();
    let run = docs(&state, &packs(), &out, &["--check"]);
    assert_eq!(run.status.code(), Some(1));
    let text = String::from_utf8_lossy(&run.stdout);
    for line in [
        format!("docs: changed: {name}/site.json"),
        String::from("docs: missing: palette.css"),
        format!("docs: not owned: {name}/rules.json.extra"),
    ] {
        assert!(text.contains(&line), "{line} in:\n{text}");
    }
}

#[test]
fn docs_build_refuses_a_directory_it_did_not_write_and_removes_its_stale_files() {
    let dir = packs()[0].clone();
    let state = scratch("docs-state-foreign");
    trust(&state, &dir);
    let foreign = scratch("docs-foreign");
    std::fs::write(foreign.join("notes.md"), "mine").unwrap();
    let run = docs(&state, std::slice::from_ref(&dir), &foreign, &[]);
    assert_eq!(run.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&run.stderr).contains("no index.json of a docs build"));
    assert_eq!(
        std::fs::read_to_string(foreign.join("notes.md")).unwrap(),
        "mine"
    );
    let own = scratch("docs-own");
    assert_eq!(
        docs(&state, std::slice::from_ref(&dir), &own, &[])
            .status
            .code(),
        Some(0)
    );
    std::fs::create_dir_all(own.join("gone")).unwrap();
    std::fs::write(own.join("gone/old.mdx"), "old").unwrap();
    let run = docs(&state, std::slice::from_ref(&dir), &own, &[]);
    assert_eq!(run.status.code(), Some(0));
    assert!(String::from_utf8_lossy(&run.stdout).contains("docs: removed: gone/old.mdx"));
    assert!(!own.join("gone").exists());
}

// --- quality ---

/// The measures of the KPI question, in the order of metaspec's catalogue.
fn kpi_measures() -> Vec<String> {
    let text = std::fs::read_to_string(repo().join("kpis/catalogue.yaml")).unwrap();
    let catalogue: Value = serde_yaml_ng::from_str(&text).unwrap();
    catalogue["kpis"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|row| row["measure"] == "kpi_catalogue")
        .map(|row| row["id"].as_str().unwrap().to_string())
        .collect()
}

#[test]
fn quality_kpis_json_follows_the_schema_and_holds_every_measure_of_the_question() {
    let measures = kpi_measures();
    assert_eq!(measures.len(), 10);
    for dir in packs() {
        let name = dir.file_name().unwrap().to_string_lossy().into_owned();
        let out = on_pack(&["quality", "kpis"], &dir, &["--json"]);
        assert_eq!(
            out.status.code(),
            Some(0),
            "{name}: {}",
            String::from_utf8_lossy(&out.stderr)
        );
        let report: Value = serde_json::from_slice(&out.stdout).unwrap();
        assert_eq!(
            schema("metaspec-quality-1.schema.json", &report),
            Vec::<String>::new(),
            "{name}"
        );
        let got: Vec<&str> = report["measurements"]
            .as_array()
            .unwrap()
            .iter()
            .map(|m| m["measure"].as_str().unwrap())
            .collect();
        assert_eq!(got, measures, "{name}");
        for measure in ["coverage.blocks", "completeness.fields", "planned"] {
            let want: Value = serde_json::from_str(
                &std::fs::read_to_string(
                    repo().join(format!("fixtures/expected/{name}/quality/{measure}.json")),
                )
                .unwrap(),
            )
            .unwrap();
            let m = report["measurements"]
                .as_array()
                .unwrap()
                .iter()
                .find(|m| m["measure"] == measure)
                .unwrap();
            assert_eq!(m, &want, "{name} {measure}");
        }
    }
}

#[test]
fn quality_kpis_prints_one_line_per_measure_and_refuses_bad_usage_with_2() {
    let dir = &packs()[0];
    let out = on_pack(&["quality", "kpis"], dir, &[]);
    assert_eq!(out.status.code(), Some(0));
    let text = String::from_utf8(out.stdout).unwrap();
    for measure in kpi_measures() {
        assert!(
            text.lines().any(|l| l.starts_with(&format!("{measure}: "))),
            "{measure}: {text}"
        );
    }
    let bad = metaspec(&["quality", "kpis", "--pack", "."]);
    assert_eq!(bad.status.code(), Some(2));
    let unknown = metaspec(&["quality", "kpis", "no-such-pack", "--pack", "."]);
    assert_eq!(unknown.status.code(), Some(2));
}

// --- the quality page ---

/// The recorded KPI report of a fixture pack, `fixtures/quality-reports/<pack>/kpis.json`: what
/// `metaspec quality kpis` printed for it when the quality page was built. The golden quality
/// page is rendered from it, never from the live output, so a later measure changes neither the
/// recorded report nor the golden. It is written again, with [`regenerate`], only when the page
/// is meant to change.
fn recorded_report(name: &str) -> PathBuf {
    repo().join(format!("fixtures/quality-reports/{name}/kpis.json"))
}

/// The command that writes the recorded KPI report of a fixture pack again, run in the
/// repository root.
fn regenerate(name: &str) -> String {
    format!(
        "target/debug/metaspec quality kpis --manifest fixtures/manifests/{name}.yaml --pack fixtures/packs/{name} --json > fixtures/quality-reports/{name}/kpis.json"
    )
}

/// The recorded specification report of a fixture pack,
/// `fixtures/quality-reports/<pack>/spec.json`: what `metaspec quality spec` printed for it with
/// the stub `fixtures/ess/ess` when the specification section of the quality page was built. The
/// golden quality page is rendered from it and the KPI report, never from the live output, so a
/// measure story of the specification question changes neither. It is written again, with
/// [`regenerate_spec`], only when the page is meant to change.
fn recorded_spec_report(name: &str) -> PathBuf {
    repo().join(format!("fixtures/quality-reports/{name}/spec.json"))
}

/// The command that writes the recorded specification report of a fixture pack again, run in
/// the repository root: the stub ess answers, and its answers are cached under target/.
fn regenerate_spec(name: &str) -> String {
    format!(
        "METASPEC_ESS=fixtures/ess/ess XDG_CACHE_HOME=$PWD/target/quality-spec-cache target/debug/metaspec quality spec --manifest fixtures/manifests/{name}.yaml --pack fixtures/packs/{name} --json > fixtures/quality-reports/{name}/spec.json"
    )
}

/// The measures of the specification question, in the order of metaspec's catalogue.
fn spec_measures() -> Vec<String> {
    let text = std::fs::read_to_string(repo().join("kpis/catalogue.yaml")).unwrap();
    let catalogue: Value = serde_yaml_ng::from_str(&text).unwrap();
    catalogue["kpis"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|row| row["measure"] == "specification")
        .map(|row| row["id"].as_str().unwrap().to_string())
        .collect()
}

fn read_json(path: &Path) -> Value {
    let text = std::fs::read_to_string(path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    serde_json::from_str(&text).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

/// The report a quality page carries for one question, in its data element.
fn quality_data(html: &str, question: &str) -> Value {
    let start = format!("<script type=\"application/json\" id=\"metaspec-quality-{question}\">");
    let from = html
        .find(&start)
        .unwrap_or_else(|| panic!("a data element of {question}"))
        + start.len();
    let to = from + html[from..].find("</script>").unwrap();
    serde_json::from_str(&html[from..to]).expect("the data is JSON")
}

/// What a page must not hold: a path of this machine, a request, a script that runs.
fn assert_self_contained(what: &str, html: &str) {
    assert!(
        !html.contains(&*repo().to_string_lossy()),
        "{what}: a path of this machine"
    );
    assert!(
        !html.contains("<link") && !html.contains("src=\""),
        "{what}: self-contained"
    );
    assert_eq!(
        html.matches("<script").count(),
        html.matches("<script type=\"application/json\"").count(),
        "{what}: no script that runs"
    );
}

#[test]
fn the_recorded_kpi_report_of_each_fixture_pack_follows_the_schema_and_holds_every_measure() {
    for dir in packs() {
        let name = dir.file_name().unwrap().to_string_lossy().into_owned();
        let path = recorded_report(&name);
        assert!(
            path.is_file(),
            "{name}: no recorded report; write it with: {}",
            regenerate(&name)
        );
        let report = read_json(&path);
        assert_eq!(
            schema("metaspec-quality-1.schema.json", &report),
            Vec::<String>::new(),
            "{name}: write it again with: {}",
            regenerate(&name)
        );
        assert_eq!(report["pack"], name.as_str());
        assert_eq!(report["question"], "kpi_catalogue");
        let got: Vec<&str> = report["measurements"]
            .as_array()
            .unwrap()
            .iter()
            .map(|m| m["measure"].as_str().unwrap())
            .collect();
        assert_eq!(
            got,
            kpi_measures(),
            "{name}: write it again with: {}",
            regenerate(&name)
        );
    }
}

#[test]
fn the_recorded_spec_report_of_each_fixture_pack_follows_the_schema_and_holds_every_measure() {
    let measures = spec_measures();
    assert!(
        !measures.is_empty(),
        "the catalogue has a specification question"
    );
    for dir in packs() {
        let name = dir.file_name().unwrap().to_string_lossy().into_owned();
        let path = recorded_spec_report(&name);
        assert!(
            path.is_file(),
            "{name}: no recorded specification report; write it with: {}",
            regenerate_spec(&name)
        );
        let report = read_json(&path);
        assert_eq!(
            schema("metaspec-quality-1.schema.json", &report),
            Vec::<String>::new(),
            "{name}: write it again with: {}",
            regenerate_spec(&name)
        );
        assert_eq!(report["pack"], name.as_str());
        assert_eq!(report["question"], "specification");
        let got: Vec<&str> = report["measurements"]
            .as_array()
            .unwrap()
            .iter()
            .map(|m| m["measure"].as_str().unwrap())
            .collect();
        assert_eq!(
            got,
            measures,
            "{name}: write it again with: {}",
            regenerate_spec(&name)
        );
    }
}

/// The compiled model of a blocks directory for an in-process load: `ess specify compile` runs
/// once per digest of `ess --version` and the files of the directory, and the result is kept
/// under the target directory, so every later run reads it.
fn compiled_once(blocks: &Path) -> Result<Value, String> {
    let version = Command::new("ess")
        .arg("--version")
        .current_dir(blocks)
        .output()
        .map_err(|e| format!("ess cannot be started: {e}"))?;
    let mut files = Vec::new();
    let mut dirs = vec![blocks.to_path_buf()];
    while let Some(dir) = dirs.pop() {
        for entry in std::fs::read_dir(&dir).into_iter().flatten().flatten() {
            let path = entry.path();
            if path.is_dir() {
                dirs.push(path);
            } else {
                files.push(path);
            }
        }
    }
    files.sort();
    let mut sources = version.stdout;
    for file in &files {
        sources.extend_from_slice(
            file.strip_prefix(blocks)
                .unwrap()
                .to_string_lossy()
                .as_bytes(),
        );
        sources.push(0);
        sources.extend(std::fs::read(file).unwrap_or_default());
        sources.push(0);
    }
    let key = metaspec_core::search::result::digest(&sources).replace(':', "-");
    let cache = Path::new(env!("CARGO_TARGET_TMPDIR")).join("ess-compile");
    let path = cache.join(format!("{key}.json"));
    if let Ok(text) = std::fs::read_to_string(&path)
        && let Ok(value) = serde_json::from_str(&text)
    {
        return Ok(value);
    }
    let value = metaspec_core::ess_compile(blocks)?;
    std::fs::create_dir_all(&cache).map_err(|e| e.to_string())?;
    let partial = cache.join(format!("{key}.{}.tmp", std::process::id()));
    std::fs::write(&partial, value.to_string()).map_err(|e| e.to_string())?;
    std::fs::rename(&partial, &path).map_err(|e| e.to_string())?;
    Ok(value)
}

/// D334: each recorded report of a fixture pack names the `source_digest` of the pack as it is
/// loaded now, so an edit of a fixture pack fails here with the command that writes the report
/// again, never later as a golden that silently shows old numbers. No measure runs here.
#[test]
fn the_recorded_reports_of_each_fixture_pack_name_the_source_digest_of_the_pack_as_it_is() {
    for dir in packs() {
        let name = dir.file_name().unwrap().to_string_lossy().into_owned();
        let (report, pack) = metaspec_core::load(&dir, &manifest_of(&dir), &compiled_once);
        let pack = pack.unwrap_or_else(|| panic!("{name}: {:?}", report.errors));
        let now = metaspec_core::quality::registry::source_digest(&pack);
        for (path, again) in [
            (recorded_report(&name), regenerate(&name)),
            (recorded_spec_report(&name), regenerate_spec(&name)),
        ] {
            let recorded = read_json(&path);
            assert!(
                recorded["source_digest"] == now.as_str(),
                "{name}: {} names the sources {}, the pack is {now} now; write it again with: {again}",
                path.strip_prefix(repo()).unwrap().display(),
                recorded["source_digest"]
            );
        }
    }
}

#[test]
fn render_with_the_recorded_reports_writes_the_committed_quality_page() {
    let bless = std::env::var("METASPEC_BLESS").as_deref() == Ok("1");
    for dir in packs() {
        let name = dir.file_name().unwrap().to_string_lossy().into_owned();
        let state = scratch(&format!("quality-state-{name}"));
        let out = scratch(&format!("quality-pages-{name}"));
        assert_eq!(trust(&state, &dir).status.code(), Some(0), "{name}");
        let path = recorded_report(&name);
        let spec_path = recorded_spec_report(&name);
        let run = render(
            &state,
            &dir,
            &out,
            &[
                "--quality",
                path.to_str().unwrap(),
                "--quality",
                spec_path.to_str().unwrap(),
            ],
        );
        assert_eq!(
            run.status.code(),
            Some(0),
            "{name}: {}",
            String::from_utf8_lossy(&run.stderr)
        );
        let stdout = String::from_utf8_lossy(&run.stdout);
        assert!(stdout.contains(QUALITY_PAGE), "{name}: {stdout}");

        let html = std::fs::read_to_string(out.join(QUALITY_PAGE)).unwrap();
        assert_self_contained(&name, &html);
        let golden = repo().join(format!("fixtures/expected/{name}/pages/{QUALITY_PAGE}"));
        if bless {
            std::fs::create_dir_all(golden.parent().unwrap()).unwrap();
            std::fs::write(&golden, &html).unwrap();
        } else {
            let want = std::fs::read_to_string(&golden)
                .unwrap_or_else(|e| panic!("{name}: {e} (METASPEC_BLESS=1 writes it)"));
            assert!(
                want == html,
                "{name} {QUALITY_PAGE} differs from the committed page (METASPEC_BLESS=1 rewrites it)"
            );
        }

        let kpis = read_json(&path);
        let spec = read_json(&spec_path);
        let kpi_section = html
            .find("<section id=\"question-kpi_catalogue\"")
            .unwrap_or_else(|| panic!("{name}: a section of the KPI report"));
        let spec_section = html
            .find("<section id=\"question-specification\"")
            .unwrap_or_else(|| panic!("{name}: a section of the specification report"));
        assert!(kpi_section < spec_section, "{name}: KPI section first");
        assert_eq!(html.matches("<section id=\"question-").count(), 2, "{name}");
        assert_eq!(quality_data(&html, "kpi_catalogue"), kpis, "{name}");
        assert_eq!(quality_data(&html, "specification"), spec, "{name}");
        for (report, from, to) in [
            (&kpis, kpi_section, spec_section),
            (&spec, spec_section, html.find("</main>").unwrap()),
        ] {
            // Each measure in the section of its own report.
            let section = &html[from..to];
            for m in report["measurements"].as_array().unwrap() {
                let measure = m["measure"].as_str().unwrap();
                assert!(
                    section.contains(&format!("<tr id=\"measure-{measure}\">")),
                    "{name}: a row of {measure}"
                );
                assert!(
                    section.contains(m["unit"].as_str().unwrap()),
                    "{name} {measure}"
                );
                match m["reading"]["kind"].as_str().unwrap() {
                    "value" => assert!(
                        section.contains(&format!(">{}<", m["reading"]["value"])),
                        "{name}: the value of {measure}"
                    ),
                    _ => assert!(
                        section.contains(m["reading"]["gap"].as_str().unwrap()),
                        "{name}: the gap of {measure}"
                    ),
                }
                for b in m["behind"].as_array().unwrap() {
                    // A name as the page writes it: a link's id holds `->`.
                    let behind =
                        format!("<code>{}</code>", matrix_esc(b["name"].as_str().unwrap()));
                    assert!(section.contains(&behind), "{name} {measure}: {behind}");
                }
            }
        }

        let index = std::fs::read_to_string(out.join("index.html")).unwrap();
        assert!(
            index.contains(&format!("<a href=\"{QUALITY_PAGE}\">")),
            "{name}: the index links the quality page"
        );
        let without: String = index
            .lines()
            .filter(|l| !l.contains(&format!("href=\"{QUALITY_PAGE}\"")))
            .map(|l| format!("{l}\n"))
            .collect();
        // Under bless the committed index is written by the render golden test, maybe not yet.
        if !bless {
            let committed = std::fs::read_to_string(
                repo().join(format!("fixtures/expected/{name}/pages/index.html")),
            )
            .unwrap();
            assert!(
                without == committed,
                "{name}: but for the line of its link, the index is the committed one"
            );
        }
    }
}

#[test]
fn every_measure_of_every_report_given_is_shown_and_the_questions_keep_their_order() {
    let dir = &packs()[0];
    let name = dir.file_name().unwrap().to_string_lossy().into_owned();
    let state = scratch("quality-more-state");
    let out = scratch("quality-more-pages");
    let mut kpis = read_json(&recorded_report(&name));
    kpis["measurements"]
        .as_array_mut()
        .unwrap()
        .push(serde_json::json!({
            "measure": "invented.later",
            "unit": "count",
            "direction": "lower_is_better",
            "reading": {"kind": "value", "value": 3},
            "behind": [{"kind": "file", "name": "invented-file"}]
        }));
    let mut spec = kpis.clone();
    spec["question"] = "specification".into();
    spec["measurements"] = serde_json::json!([{
        "measure": "invented.spec",
        "unit": "share",
        "direction": "higher_is_better",
        "reading": {"kind": "gap", "gap": "the pack has no invented input"},
        "behind": []
    }]);
    spec["gaps"] = serde_json::json!([{
        "kind": "measure",
        "feature": "invented.spec",
        "needs": "L3",
        "summary": "the pack has no invented input"
    }]);
    for report in [&kpis, &spec] {
        assert_eq!(
            schema("metaspec-quality-1.schema.json", report),
            Vec::<String>::new()
        );
    }
    let kpis_file = state.join("kpis.json");
    let spec_file = state.join("spec.json");
    std::fs::write(&kpis_file, kpis.to_string()).unwrap();
    std::fs::write(&spec_file, spec.to_string()).unwrap();
    let run = render(
        &state,
        dir,
        &out,
        &[
            "--quality",
            spec_file.to_str().unwrap(),
            "--quality",
            kpis_file.to_str().unwrap(),
        ],
    );
    assert_eq!(
        run.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&run.stderr)
    );
    let html = std::fs::read_to_string(out.join(QUALITY_PAGE)).unwrap();
    assert_self_contained(&name, &html);
    for want in [
        "<tr id=\"measure-invented.later\">",
        "<code>invented-file</code>",
        "<tr id=\"measure-invented.spec\">",
        "the pack has no invented input",
        "L3",
    ] {
        assert!(html.contains(want), "{want}");
    }
    let first = html
        .find("id=\"question-kpi_catalogue\"")
        .expect("the KPI section");
    let second = html
        .find("id=\"question-specification\"")
        .expect("the specification section");
    assert!(
        first < second,
        "the questions in the order of the catalogue"
    );
    assert_eq!(quality_data(&html, "kpi_catalogue"), kpis);
    assert_eq!(quality_data(&html, "specification"), spec);
}

#[test]
fn render_refuses_a_report_it_cannot_use_with_1_and_writes_no_quality_page() {
    let all = packs();
    let (dir, other) = (&all[0], &all[1]);
    let name = dir.file_name().unwrap().to_string_lossy().into_owned();
    let other_name = other.file_name().unwrap().to_string_lossy().into_owned();
    let state = scratch("quality-refused-state");
    let not_json = state.join("not-json.json");
    std::fs::write(&not_json, "not json").unwrap();
    let not_a_report = state.join("empty.json");
    std::fs::write(&not_a_report, "{}").unwrap();
    let own = recorded_report(&name);
    let cases: Vec<(&str, Vec<PathBuf>)> = vec![
        ("a file that is not JSON", vec![not_json]),
        ("JSON that is no report", vec![not_a_report]),
        (
            "a file that does not exist",
            vec![state.join("missing.json")],
        ),
        (
            "the report of another pack",
            vec![recorded_report(&other_name)],
        ),
        ("two reports of one question", vec![own.clone(), own]),
    ];
    for (i, (case, reports)) in cases.into_iter().enumerate() {
        let out = scratch(&format!("quality-refused-{i}"));
        let mut extra = Vec::new();
        for report in &reports {
            extra.push("--quality");
            extra.push(report.to_str().unwrap());
        }
        let run = render(&state, dir, &out, &extra);
        let stderr = String::from_utf8_lossy(&run.stderr);
        assert_eq!(run.status.code(), Some(1), "{case}: {stderr}");
        assert!(stderr.contains("quality"), "{case}: {stderr}");
        assert!(!out.join(QUALITY_PAGE).exists(), "{case}: no quality page");
        let index = std::fs::read_to_string(out.join("index.html"))
            .unwrap_or_else(|e| panic!("{case}: the pages are written first: {e}"));
        assert!(
            !index.contains(QUALITY_PAGE),
            "{case}: the index links nothing"
        );
    }
}

/// `metaspec quality spec` with the stub `fixtures/ess/ess` (METASPEC_ESS) and a cache of the
/// test (XDG_CACHE_HOME): exit 0, the report follows the schema, holds every measure of the
/// question `specification` in the order of the catalogue, and the measures of
/// story:spec-quality-static equal their goldens (honesty: the committed fixture packs hold no
/// marker, so only its kind is checked here). A manifest without a tool lists `check` as a gap
/// of kind `verb` that needs L3.
#[test]
fn quality_spec_json_follows_the_schema_with_the_stub_ess_and_lists_each_verb_not_declared() {
    let text = std::fs::read_to_string(repo().join("kpis/catalogue.yaml")).unwrap();
    let catalogue: Value = serde_yaml_ng::from_str(&text).unwrap();
    let measures: Vec<String> = catalogue["kpis"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|row| row["measure"] == "specification")
        .map(|row| row["id"].as_str().unwrap().to_string())
        .collect();
    let cache = scratch("quality-spec-cache");
    let spec = |manifest: &Path, dir: &Path| -> Output {
        Command::new(env!("CARGO_BIN_EXE_metaspec"))
            .env("METASPEC_ESS", repo().join("fixtures/ess/ess"))
            .env("XDG_CACHE_HOME", &cache)
            .args([
                OsStr::new("quality"),
                "spec".as_ref(),
                "--manifest".as_ref(),
            ])
            .arg(manifest)
            .arg("--pack")
            .arg(dir)
            .arg("--json")
            .output()
            .expect("metaspec starts")
    };
    for dir in packs() {
        let name = dir.file_name().unwrap().to_string_lossy().into_owned();
        let out = spec(&manifest_of(&dir), &dir);
        assert_eq!(
            out.status.code(),
            Some(0),
            "{name}: {}",
            String::from_utf8_lossy(&out.stderr)
        );
        let report: Value = serde_json::from_slice(&out.stdout).unwrap();
        assert_eq!(
            schema("metaspec-quality-1.schema.json", &report),
            Vec::<String>::new(),
            "{name}"
        );
        assert_eq!(report["question"], "specification");
        let got: Vec<&str> = report["measurements"]
            .as_array()
            .unwrap()
            .iter()
            .map(|m| m["measure"].as_str().unwrap())
            .collect();
        assert_eq!(got, measures, "{name}");
        for measure in [
            "validity.refusals",
            "validity.warnings",
            "ess_completeness.unscenarioed",
            "ess_completeness.unanswered",
            "ess_completeness.outside",
            "adoption_level",
        ] {
            let want: Value = serde_json::from_str(
                &std::fs::read_to_string(
                    repo().join(format!("fixtures/expected/{name}/quality/{measure}.json")),
                )
                .unwrap(),
            )
            .unwrap();
            let m = report["measurements"]
                .as_array()
                .unwrap()
                .iter()
                .find(|m| m["measure"] == measure)
                .unwrap();
            assert_eq!(m, &want, "{name} {measure}");
        }
        let honesty = report["measurements"]
            .as_array()
            .unwrap()
            .iter()
            .find(|m| m["measure"] == "honesty")
            .unwrap();
        assert_eq!(honesty["reading"]["kind"], "value", "{name}");
        let verbs = report["gaps"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|g| g["kind"] == "verb")
            .count();
        assert_eq!(verbs, 0, "{name}: the fixture manifests declare check");
    }
    assert!(
        cache.join("metaspec/ess").is_dir(),
        "the answers are cached under XDG_CACHE_HOME"
    );

    // A manifest without its tool: check is a verb gap that needs L3, and the level is 2.
    let dir = &packs()[0];
    let manifest = std::fs::read_to_string(manifest_of(dir)).unwrap();
    let mut manifest: serde_yaml_ng::Value = serde_yaml_ng::from_str(&manifest).unwrap();
    manifest.as_mapping_mut().unwrap().remove("tool");
    let file = scratch("quality-spec-no-tool").join("manifest.yaml");
    std::fs::write(&file, serde_yaml_ng::to_string(&manifest).unwrap()).unwrap();
    let out = spec(&file, dir);
    assert_eq!(
        out.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let report: Value = serde_json::from_slice(&out.stdout).unwrap();
    let verbs: Vec<(&str, &str)> = report["gaps"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|g| g["kind"] == "verb")
        .map(|g| (g["feature"].as_str().unwrap(), g["needs"].as_str().unwrap()))
        .collect();
    assert_eq!(verbs, [("check", "L3")]);
    let level = report["measurements"]
        .as_array()
        .unwrap()
        .iter()
        .find(|m| m["measure"] == "adoption_level")
        .unwrap();
    assert_eq!(level["reading"]["value"], 2);
}

#[test]
fn quality_ratchet_sets_a_baseline_and_refuses_a_report_not_of_the_format() {
    let dir = scratch("quality-ratchet");
    let baselines = dir.join("baselines");
    let ratchet = |report: &Path| {
        metaspec(&[
            OsStr::new("quality"),
            "ratchet".as_ref(),
            report.as_os_str(),
            "--baselines".as_ref(),
            baselines.as_os_str(),
        ])
    };
    let bad = dir.join("bad.json");
    std::fs::write(&bad, "{}").unwrap();
    let refused = ratchet(&bad);
    assert_eq!(refused.status.code(), Some(1));
    let stderr = String::from_utf8_lossy(&refused.stderr);
    assert!(stderr.contains("metaspec-quality/1"), "{stderr}");
    assert!(
        !baselines.exists(),
        "nothing is written for a refused report"
    );

    let recorded = repo().join("fixtures/ratchet/harbor-kpis.json");
    let set = ratchet(&recorded);
    assert_eq!(
        set.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&set.stderr)
    );
    let report: Value = serde_json::from_slice(&std::fs::read(&recorded).unwrap()).unwrap();
    let pack = report["pack"].as_str().unwrap();
    let first = report["measurements"]
        .as_array()
        .unwrap()
        .iter()
        .find(|m| m["reading"]["kind"] == "value")
        .unwrap();
    let file = baselines
        .join(pack)
        .join(format!("{}.json", first["measure"].as_str().unwrap()));
    let baseline: Value = serde_json::from_slice(&std::fs::read(&file).unwrap()).unwrap();
    assert_eq!(baseline["value"], first["reading"]["value"]);
}

/// Adversarial pass: a KPI row whose id is the empty string. `pack check` loads the pack;
/// `quality kpis` must print its report (exit 0), not refuse it because the row's name behind
/// `completeness.fields` breaks the report's own schema.
#[test]
fn adversary_quality_kpis_prints_the_report_of_a_pack_with_a_kpi_row_whose_id_is_empty() {
    let from = &packs()[0];
    let name = from.file_name().unwrap();
    let dir = scratch("quality-empty-id").join(name);
    copy(from, &dir);
    let manifest: Value =
        serde_yaml_ng::from_str(&std::fs::read_to_string(manifest_of(&dir)).unwrap()).unwrap();
    let path = dir.join(manifest["kpis"]["path"].as_str().unwrap());
    let mut catalogue: Value =
        serde_yaml_ng::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
    catalogue["kpis"]
        .as_array_mut()
        .unwrap()
        .push(serde_json::json!({"id": ""}));
    std::fs::write(&path, serde_yaml_ng::to_string(&catalogue).unwrap()).unwrap();

    let check = on_pack(&["pack", "check"], &dir, &[]);
    assert_eq!(
        check.status.code(),
        Some(0),
        "pack check loads the pack: {}",
        String::from_utf8_lossy(&check.stderr)
    );
    let out = on_pack(&["quality", "kpis"], &dir, &["--json"]);
    assert_eq!(
        out.status.code(),
        Some(0),
        "quality kpis on a pack that loads: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

fn copy(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).unwrap();
    for entry in std::fs::read_dir(from).unwrap().flatten() {
        let path = entry.path();
        let target = to.join(entry.file_name());
        if path.is_dir() {
            copy(&path, &target);
        } else {
            std::fs::copy(&path, &target).unwrap();
        }
    }
}

/// Adversarial pass (story:kpi-quality-page): render into a directory an earlier render with a
/// report already wrote. A refused report must leave no quality page, not the earlier one with
/// the earlier report's numbers beside an index that no longer links it.
#[test]
fn adversary_a_refused_report_leaves_no_quality_page_of_an_earlier_render() {
    let all = packs();
    let (dir, other) = (&all[0], &all[1]);
    let name = dir.file_name().unwrap().to_string_lossy().into_owned();
    let other_name = other.file_name().unwrap().to_string_lossy().into_owned();
    let state = scratch("adversary-quality-reuse-refused-state");
    let out = scratch("adversary-quality-reuse-refused-pages");
    let own = recorded_report(&name);
    let first = render(&state, dir, &out, &["--quality", own.to_str().unwrap()]);
    assert_eq!(first.status.code(), Some(0), "the first render");
    assert!(
        out.join(QUALITY_PAGE).is_file(),
        "the first render wrote the page"
    );
    let foreign = recorded_report(&other_name);
    let second = render(&state, dir, &out, &["--quality", foreign.to_str().unwrap()]);
    assert_eq!(
        second.status.code(),
        Some(1),
        "the report of another pack is refused"
    );
    assert!(
        !out.join(QUALITY_PAGE).exists(),
        "a refused report leaves no quality page in the directory, yet the earlier one is still there"
    );
}

/// Adversarial pass (story:kpi-quality-page): render without a report into a directory an
/// earlier render with a report wrote. The index links no quality page; the earlier page with
/// the earlier report's numbers must not stay behind it.
#[test]
fn adversary_render_without_a_report_leaves_no_quality_page_of_an_earlier_render() {
    let dir = &packs()[0];
    let name = dir.file_name().unwrap().to_string_lossy().into_owned();
    let state = scratch("adversary-quality-reuse-none-state");
    let out = scratch("adversary-quality-reuse-none-pages");
    let own = recorded_report(&name);
    let first = render(&state, dir, &out, &["--quality", own.to_str().unwrap()]);
    assert_eq!(first.status.code(), Some(0), "the first render");
    let second = render(&state, dir, &out, &[]);
    assert_eq!(
        second.status.code(),
        Some(0),
        "the second render, without a report"
    );
    let index = std::fs::read_to_string(out.join("index.html")).unwrap();
    assert!(
        !index.contains(QUALITY_PAGE),
        "the index links no quality page"
    );
    assert!(
        !out.join(QUALITY_PAGE).exists(),
        "no report given, yet the quality page of the earlier render is still there"
    );
}

/// Adversarial pass (story:kpi-quality-page): what a report carries as the pack writes it (a
/// name behind a value, a gap, a summary, the digest) is escaped in the HTML, and `</script>`
/// in it does not end the data element early.
#[test]
fn adversary_the_quality_page_escapes_what_a_report_carries() {
    let dir = &packs()[0];
    let name = dir.file_name().unwrap().to_string_lossy().into_owned();
    let state = scratch("adversary-quality-escape-state");
    let out = scratch("adversary-quality-escape-pages");
    let evil = "</script><script>alert(1)</script><!--";
    let mut report = read_json(&recorded_report(&name));
    report["source_digest"] = format!("sha256:{evil}").into();
    let measurements = report["measurements"].as_array_mut().unwrap();
    measurements.push(serde_json::json!({
        "measure": "invented.evil",
        "unit": "count",
        "direction": "lower_is_better",
        "reading": {"kind": "value", "value": 2},
        "behind": [{"kind": "kpi", "name": evil}, {"kind": "file", "name": "a&b\"c'd"}]
    }));
    measurements.push(serde_json::json!({
        "measure": "invented.evilgap",
        "unit": "share",
        "direction": "higher_is_better",
        "reading": {"kind": "gap", "gap": evil},
        "behind": []
    }));
    report["gaps"]
        .as_array_mut()
        .unwrap()
        .push(serde_json::json!({
            "kind": "measure",
            "feature": "invented.evilgap",
            "needs": "L2",
            "summary": evil
        }));
    assert_eq!(
        schema("metaspec-quality-1.schema.json", &report),
        Vec::<String>::new()
    );
    let file = state.join("evil.json");
    std::fs::write(&file, report.to_string()).unwrap();
    let run = render(&state, dir, &out, &["--quality", file.to_str().unwrap()]);
    assert_eq!(
        run.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&run.stderr)
    );
    let html = std::fs::read_to_string(out.join(QUALITY_PAGE)).unwrap();
    assert_self_contained(&name, &html);
    assert!(!html.contains("<script>alert"), "a script that runs");
    assert!(!html.contains("<!--"), "a comment opened by the report");
    assert!(
        html.contains("&lt;/script&gt;&lt;script&gt;alert(1)"),
        "the name, escaped"
    );
    assert!(
        html.contains("<code>a&amp;b&quot;c&#39;d</code>"),
        "the name, escaped"
    );
    assert_eq!(
        html.matches("</script>").count(),
        1,
        "one data element, closed once"
    );
    assert_eq!(quality_data(&html, "kpi_catalogue"), report);
}

/// story:part-block-aliases: the alias is applied where the docs read a
/// document (`document.rs`), and only the core tests call `graph::read_with_aliases` directly.
/// A rendered page of a fixture pack copy, whose manifest is built here with `blocks.aliases`
/// and whose new document writes the alias word, must carry the target block in its graph and
/// draw that part in the block's group, not in the group of a block the pack does not have.
#[test]
fn alias_rendered_page_draws_the_aliased_part_in_its_block() {
    const ALIAS_WORD: &str = "zz_alias_word";
    const NO_BLOCK: &str = "zz_no_block_word";
    const UNKNOWN: &str = "block the pack does not have";
    for fixture in packs() {
        let name = fixture.file_name().unwrap().to_string_lossy().into_owned();
        let check = on_pack(&["pack", "check", "--json"], &fixture, &[]);
        let report: Value = serde_json::from_slice(&check.stdout).unwrap();
        let target = report["layers"][0]["blocks"][0]
            .as_str()
            .expect("a block of the first layer")
            .to_string();

        let root = scratch(&format!("adversary-alias-{name}"));
        let dir = root.join(&name);
        copy(&fixture, &dir);
        let text = std::fs::read_to_string(manifest_of(&fixture)).unwrap();
        let mut value: Value = serde_yaml_ng::from_str(&text).unwrap();
        value["blocks"]["aliases"] = serde_json::json!({ ALIAS_WORD: target });
        let class = value["documents"]
            .as_array()
            .unwrap()
            .iter()
            .find(|c| c["shape"] == "parts-links/1")
            .expect("a parts-links/1 class")
            .clone();
        let glob = class["paths"][0].as_str().unwrap();
        let sub = glob.rsplit_once('/').map_or("", |(d, _)| d);
        let manifest = root.join("manifest.yaml");
        std::fs::write(&manifest, serde_yaml_ng::to_string(&value).unwrap()).unwrap();
        std::fs::write(
            dir.join(sub).join("zz-alias.yaml"),
            format!(
                "parts:\n  zz_a: {{ block: {ALIAS_WORD} }}\n  zz_b: {{ block: {NO_BLOCK} }}\nlinks:\n  - {{ from: zz_a, to: zz_b, carries: zz_c }}\n"
            ),
        )
        .unwrap();

        let checked = metaspec(&[
            OsString::from("pack"),
            "check".into(),
            "--manifest".into(),
            manifest.clone().into(),
            "--pack".into(),
            dir.clone().into(),
        ]);
        assert_eq!(
            checked.status.code(),
            Some(0),
            "{name}: the manifest with the alias loads: {}",
            String::from_utf8_lossy(&checked.stdout)
        );

        let state = scratch(&format!("adversary-alias-state-{name}"));
        let out = scratch(&format!("adversary-alias-pages-{name}"));
        let run = render_with(&state, &dir, &manifest, &out, &[]);
        assert_eq!(
            run.status.code(),
            Some(0),
            "{name}: {}",
            String::from_utf8_lossy(&run.stderr)
        );
        let page = files(&out)
            .into_iter()
            .filter(|rel| rel != "index.html")
            .map(|rel| page_data(&std::fs::read_to_string(out.join(rel)).unwrap()))
            .find(|data| {
                data["document"]
                    .as_str()
                    .is_some_and(|d| d.ends_with("zz-alias.yaml"))
            })
            .unwrap_or_else(|| panic!("{name}: a page of the new document"));
        let block_of = |id: &str| {
            page["graph"]["parts"]
                .as_array()
                .unwrap()
                .iter()
                .find(|p| p["id"] == id)
                .and_then(|p| p["block"].as_str().map(String::from))
        };
        assert_eq!(
            block_of("zz_a").as_deref(),
            Some(target.as_str()),
            "{name}: the page's graph carries the block the alias names"
        );
        assert_eq!(block_of("zz_b").as_deref(), Some(NO_BLOCK), "{name}");
        let groups = |id: &str| -> Vec<String> {
            page["scenes"]
                .as_array()
                .unwrap()
                .iter()
                .flat_map(|s| s["boxes"].as_array().unwrap().iter())
                .filter(|b| b["id"] == id)
                .map(|b| b["group"].as_str().unwrap().to_string())
                .collect()
        };
        let a = groups("zz_a");
        assert!(!a.is_empty(), "{name}: the aliased part is drawn");
        assert!(
            a.iter().all(|g| g != UNKNOWN),
            "{name}: the aliased part is drawn in its block's group, not {UNKNOWN:?}: {a:?}"
        );
        let b = groups("zz_b");
        assert!(
            !b.is_empty() && b.iter().all(|g| g == UNKNOWN),
            "{name}: {b:?}"
        );
    }
}

/// The invented pair of `fixtures/extends/`: the base pack and the pack that extends it, each
/// `(directory, manifest)`. The extending pack is the one whose manifest has `extends`.
fn extends_pair() -> ((PathBuf, PathBuf), (PathBuf, PathBuf)) {
    let root = repo().join("fixtures/extends");
    let mut base = None;
    let mut extending = None;
    for entry in std::fs::read_dir(root.join("manifests")).unwrap().flatten() {
        let path = entry.path();
        let value: Value =
            serde_yaml_ng::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
        let dir = root.join(value["pack"].as_str().unwrap());
        if value.get("extends").is_some() {
            extending = Some((dir, path));
        } else {
            base = Some((dir, path));
        }
    }
    (base.unwrap(), extending.unwrap())
}

/// `<head> --manifest <extending> --pack <dir> --extends <base manifest> [--base-pack <base>]`.
fn extending_args(head: &[&str], with_base: bool) -> Vec<OsString> {
    let ((base_dir, base_manifest), (dir, manifest)) = extends_pair();
    let mut args: Vec<OsString> = head.iter().map(OsString::from).collect();
    args.extend([
        "--manifest".into(),
        manifest.into(),
        "--pack".into(),
        dir.into(),
        "--extends".into(),
        base_manifest.into(),
    ]);
    if with_base {
        args.extend(["--base-pack".into(), base_dir.into()]);
    }
    args
}

#[test]
fn inherit_without_base_pack_is_refused_on_the_command_line() {
    let out = metaspec(&extending_args(&["pack", "check", "--json"], false));
    assert_eq!(out.status.code(), Some(1));
    let report: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(schema_errors(&report), Vec::<String>::new());
    assert_eq!(report["errors"][0]["code"], "base_pack_missing", "{report}");
    assert!(
        report["errors"][0]["message"]
            .as_str()
            .unwrap()
            .contains("--base-pack"),
        "{report}"
    );
    let out = metaspec(&extending_args(&["pack", "check", "--json"], true));
    assert_eq!(
        out.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&out.stdout)
    );
}

#[test]
fn inherit_trust_digest_covers_base_tool_on_the_command_line() {
    let ((base_dir, base_manifest), _) = extends_pair();
    let state = scratch("inherit-trust");
    let digest = |out: &Output| {
        let text = String::from_utf8_lossy(&out.stdout).into_owned();
        text.split("(sha256:")
            .nth(1)
            .and_then(|rest| rest.split(')').next())
            .map(String::from)
            .unwrap_or_else(|| panic!("no digest in {text:?}"))
    };
    let out = metaspec_with(&state, &extending_args(&["trust"], false));
    assert_eq!(
        out.status.code(),
        Some(1),
        "an inherited tool needs the base"
    );
    let extending = metaspec_with(&state, &extending_args(&["trust"], true));
    assert_eq!(
        extending.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&extending.stderr)
    );
    let base = trust_with(&state, &base_dir, &base_manifest);
    assert_eq!(base.status.code(), Some(0));
    // The trust of the inherited tool covers the base directory it runs in (D66): another
    // digest than the base's own, and the output names that directory.
    assert_ne!(digest(&extending), digest(&base));
    let printed = String::from_utf8_lossy(&extending.stdout).into_owned();
    let canonical = base_dir.canonicalize().unwrap();
    assert!(
        printed.contains(canonical.to_string_lossy().as_ref()),
        "{printed}"
    );
}

#[test]
fn inherit_tool_runs_in_base_dir_when_rendered() {
    let ((base_dir, _), (dir, _)) = extends_pair();
    let state = scratch("inherit-render-state");
    let out = scratch("inherit-render");
    assert_eq!(
        metaspec_with(&state, &extending_args(&["trust"], true))
            .status
            .code(),
        Some(0)
    );
    let mut args = extending_args(&["render"], true);
    args.extend(["--out".into(), out.clone().into()]);
    let run = metaspec_with(&state, &args);
    assert_eq!(
        run.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&run.stderr)
    );
    let page = files(&out)
        .into_iter()
        .find(|f| f.ends_with(".html") && f != "index.html")
        .expect("a page of the extending pack's document");
    let data = page_data(&std::fs::read_to_string(out.join(&page)).unwrap());
    assert_eq!(data["check"]["state"], "ran", "{}", data["check"]);
    let messages: Vec<&str> = data["findings"]
        .as_array()
        .unwrap()
        .iter()
        .map(|f| f["message"].as_str().unwrap())
        .collect();
    let base = base_dir.canonicalize().unwrap();
    assert_eq!(
        messages.first().copied(),
        Some(base.to_string_lossy().as_ref())
    );
    let document = Path::new(messages[1]);
    assert!(document.is_absolute() && document.starts_with(dir.canonicalize().unwrap()));
}

#[test]
fn inherit_trust_of_an_own_tool_needs_no_base_pack() {
    let ((_, base_manifest), (dir, manifest)) = extends_pair();
    let scratch_dir = scratch("inherit-own-tool");
    let own = scratch_dir.join("own-tool.yaml");
    let text = std::fs::read_to_string(&manifest).unwrap();
    std::fs::write(&own, format!("{text}\ntool:\n  run: [sh]\n")).unwrap();
    let state = scratch("inherit-own-tool-state");
    let out = metaspec_with(
        &state,
        &[
            "trust".into(),
            "--manifest".into(),
            own.into(),
            "--pack".into(),
            dir.into(),
            "--extends".into(),
            base_manifest.into(),
        ],
    );
    assert_eq!(
        out.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn inherit_base_pack_without_extends_warns_base_pack_unused_on_the_command_line() {
    let dir = &packs()[0];
    let ((base_dir, _), _) = extends_pair();
    let mut args: Vec<OsString> = vec!["pack".into(), "check".into(), "--json".into()];
    args.extend(pack_args(dir));
    args.extend(["--base-pack".into(), base_dir.into()]);
    let out = metaspec(&args);
    assert_eq!(out.status.code(), Some(0));
    let report: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(schema_errors(&report), Vec::<String>::new());
    let codes: Vec<&str> = report["warnings"]
        .as_array()
        .unwrap()
        .iter()
        .map(|w| w["code"].as_str().unwrap())
        .collect();
    assert_eq!(codes, vec!["base_pack_unused"], "{report}");
}

/// Adversarial pass (story:block-groups): a copy of the harbor fixture whose document `marina`
/// has the split value of the parts in `values` replaced (part id, new value), and one link more
/// between the first two of them (a copy of the name of a link of the document), so the
/// drill-down view of their group draws an edge. Renders it and returns the page of `marina`.
fn group_adversary_page(name: &str, values: &[(&str, &str)]) -> String {
    let fixture = packs()
        .into_iter()
        .find(|d| d.ends_with("harbor"))
        .expect("the harbor fixture");
    let root = scratch(name);
    let dir = root.join("harbor");
    copy(&fixture, &dir);
    let path = dir.join("harbors/marina.yaml");
    let text = std::fs::read_to_string(&path).unwrap();
    let mut out = String::new();
    let mut carries = None;
    for line in text.lines() {
        let mut line = line.to_string();
        for (part, value) in values {
            if line.trim_start().starts_with(&format!("{part}:")) {
                // `<id>: { block: <block>, <field>: <value> }`: the last value replaced.
                let (head, _) = line.rsplit_once(": ").unwrap();
                line = format!("{head}: \"{value}\" }}");
            }
        }
        if carries.is_none()
            && let Some((_, name)) = line.rsplit_once("carries: ")
        {
            carries = Some(name.trim_end_matches(" }").trim().to_string());
        }
        out.push_str(&line);
        out.push('\n');
    }
    out.push_str(&format!(
        "  - {{ from: {}, to: {}, carries: {} }}\n",
        values[0].0,
        values[1].0,
        carries.expect("a link of the document")
    ));
    std::fs::write(&path, out).unwrap();
    let state = scratch(&format!("{name}-state"));
    let pages = scratch(&format!("{name}-pages"));
    let manifest = manifest_of(&fixture);
    assert_eq!(trust_with(&state, &dir, &manifest).status.code(), Some(0));
    let run = render_with(&state, &dir, &manifest, &pages, &[]);
    assert_eq!(
        run.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&run.stderr)
    );
    std::fs::read_to_string(pages.join("plan/marina.html")).unwrap()
}

/// The values of an attribute in a page, in order.
fn group_adversary_attrs<'a>(html: &'a str, attr: &str) -> Vec<&'a str> {
    let key = format!(" {attr}=\"");
    html.match_indices(&key)
        .map(|(at, _)| {
            let from = at + key.len();
            &html[from..from + html[from..].find('"').unwrap()]
        })
        .collect()
}

#[test]
fn group_adversary_two_values_that_differ_by_a_slash_and_a_dot_keep_their_svg_ids_apart() {
    let html = group_adversary_page(
        "group-adv-slash",
        &[
            ("sloop", "a/b"),
            ("yawl", "a/b"),
            ("dinghy", "a.b"),
            ("schooner", "a.b"),
        ],
    );
    let views: Vec<&str> = group_adversary_attrs(&html, "id")
        .into_iter()
        .filter(|id| id.starts_with("view-") && !id.ends_with("-h"))
        .collect();
    assert!(
        views.iter().any(|v| v.ends_with("~3da/b"))
            && views.iter().any(|v| v.ends_with("~3da~2eb")),
        "the two group views are drawn: {views:?}"
    );
    let mut seen = std::collections::BTreeMap::new();
    for id in group_adversary_attrs(&html, "id") {
        *seen.entry(id).or_insert(0) += 1;
    }
    let twice: Vec<(&str, i32)> = seen.into_iter().filter(|(_, n)| *n > 1).collect();
    assert!(
        twice.is_empty(),
        "every id of the page is one element; the views of the groups a/b and a.b share: {twice:?}"
    );
}

#[test]
fn group_adversary_a_value_with_a_space_keeps_the_svg_references_whole() {
    let html = group_adversary_page(
        "group-adv-space",
        &[("sloop", "eu west"), ("yawl", "eu west")],
    );
    let ids: std::collections::BTreeSet<&str> =
        group_adversary_attrs(&html, "id").into_iter().collect();
    assert!(
        ids.iter()
            .any(|id| id.starts_with("view-") && id.ends_with("~3deu~20west")),
        "the group view is drawn"
    );
    let mut broken = Vec::new();
    for refs in group_adversary_attrs(&html, "aria-labelledby") {
        for token in refs.split_ascii_whitespace() {
            if !ids.contains(token) {
                broken.push(format!("aria-labelledby names no element: {token}"));
            }
        }
    }
    for target in group_adversary_attrs(&html, "marker-end") {
        if target.chars().any(|c| c.is_ascii_whitespace()) {
            broken.push(format!("marker-end is no CSS url: {target}"));
        }
    }
    assert!(
        broken.is_empty(),
        "an SVG of the page refers to its own ids by a text that is not one token: {broken:?}"
    );
}

/// Adversary pass 1, decision 4: the docs site pairs a scene with its `<id>/edges` switch only
/// when the layout made it as that view's edges view. A group of the value `x` and a group of the
/// value `x/edges` are two group views: two drawings, no switch.
#[test]
fn group_values_x_and_x_edges_are_two_views_without_a_switch() {
    let fixture = packs()
        .into_iter()
        .find(|d| d.ends_with("harbor"))
        .expect("the harbor fixture");
    let root = scratch("group-x-edges");
    let dir = root.join("harbor");
    copy(&fixture, &dir);
    let path = dir.join("harbors/marina.yaml");
    let values = [
        ("sloop", "x"),
        ("yawl", "x"),
        ("dinghy", "x/edges"),
        ("schooner", "x/edges"),
    ];
    let text = std::fs::read_to_string(&path).unwrap();
    let mut out = String::new();
    for line in text.lines() {
        let mut line = line.to_string();
        for (part, value) in values {
            if line.trim_start().starts_with(&format!("{part}:")) {
                let (head, _) = line.rsplit_once(": ").unwrap();
                line = format!("{head}: \"{value}\" }}");
            }
        }
        out.push_str(&line);
        out.push('\n');
    }
    std::fs::write(&path, out).unwrap();
    let state = scratch("group-x-edges-state");
    assert_eq!(trust(&state, &dir).status.code(), Some(0));
    let site = scratch("group-x-edges-site");
    let run = docs(&state, std::slice::from_ref(&dir), &site, &[]);
    assert_eq!(
        run.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&run.stderr)
    );
    let page: Value = serde_json::from_str(
        &std::fs::read_to_string(site.join("harbor/pages/plan/marina.json")).unwrap(),
    )
    .unwrap();
    let mut drawn = Vec::new();
    for (key, data) in page["data"].as_object().unwrap() {
        if !key.starts_with("scene-") {
            continue;
        }
        if let Some(views) = data.get("views").and_then(Value::as_array) {
            let ids: Vec<&str> = views
                .iter()
                .map(|v| v["view"]["id"].as_str().unwrap())
                .collect();
            assert!(
                ids.iter()
                    .all(|id| !id.ends_with("=x") && !id.ends_with("=x/edges")),
                "{key}: a switch pairs the group views {ids:?}"
            );
        } else {
            drawn.push(data["view"]["id"].as_str().unwrap().to_string());
        }
    }
    assert!(
        drawn.iter().any(|id| id.ends_with("=x"))
            && drawn.iter().any(|id| id.ends_with("=x/edges")),
        "both group views are drawings of their own: {drawn:?}"
    );
}

/// The fixture view with `where` and its manifest, read from the harbor fixture's manifest: no
/// word of a pack in the code. Returns the manifest, the view's position and the view.
fn selector_view(dir: &Path) -> (Value, usize, Value) {
    let text = std::fs::read_to_string(manifest_of(dir)).unwrap();
    let manifest: Value = serde_yaml_ng::from_str(&text).unwrap();
    let views = manifest["documents"][0]["views"].as_array().unwrap();
    let k = views
        .iter()
        .position(|v| v.get("where").is_some())
        .expect("a view with where in the harbor manifest");
    let view = views[k].clone();
    (manifest, k, view)
}

/// Whether a part of a page's graph is one `where` selects: each field holds one of its values.
fn selector_where_holds(part: &Value, r#where: &Value) -> bool {
    r#where.as_object().unwrap().iter().all(|(field, values)| {
        let text = match &part["fields"][field] {
            Value::String(s) => s.clone(),
            Value::Number(n) => n.to_string(),
            Value::Bool(b) => b.to_string(),
            _ => return false,
        };
        values.as_array().unwrap().iter().any(|v| v == &text)
    })
}

/// Whether a link name is one the view's `carries` names (exactly, or by a prefix `<p>*`).
fn selector_carries_holds(name: Option<&str>, carries: &Value) -> bool {
    let Some(list) = carries.as_array() else {
        return true;
    };
    let Some(name) = name else { return false };
    list.iter()
        .map(|c| c.as_str().unwrap())
        .any(|c| match c.strip_suffix('*') {
            Some(prefix) => name.starts_with(prefix),
            None => name == c,
        })
}

fn selector_ids(
    items: &Value,
    keep: impl Fn(&Value) -> bool,
) -> std::collections::BTreeSet<String> {
    items
        .as_array()
        .unwrap()
        .iter()
        .filter(|x| keep(x))
        .map(|x| x["id"].as_str().unwrap().to_string())
        .collect()
}

#[test]
fn view_selector_fixture_page_holds_the_selected_parts_and_links_only() {
    let dir = packs()
        .into_iter()
        .find(|d| d.ends_with("harbor"))
        .expect("the harbor fixture");
    let (_, _, view) = selector_view(&dir);
    let id = view["id"].as_str().unwrap();
    assert!(
        view["carries"]
            .as_array()
            .is_some_and(|c| c.iter().any(|c| c.as_str().unwrap().ends_with('*'))),
        "the view names a prefix pattern"
    );
    let state = scratch("selector-state");
    let out = scratch("selector-pages");
    trust(&state, &dir);
    assert_eq!(render(&state, &dir, &out, &[]).status.code(), Some(0));
    let (mut dropped_parts, mut dropped_links, mut shown_links) = (0, 0, 0);
    let mut pages = 0;
    // The document pages, not their focus pages below `plan/<stem>/focus/` (story:focus-pages).
    for rel in files(&out)
        .into_iter()
        .filter(|f| f.starts_with("plan/") && f.matches('/').count() == 1)
    {
        let html = std::fs::read_to_string(out.join(&rel)).unwrap();
        let data = page_data(&html);
        let graph = &data["graph"];
        let scene = data["scenes"]
            .as_array()
            .unwrap()
            .iter()
            .find(|s| s["view"]["id"] == id)
            .unwrap_or_else(|| panic!("{rel}: the view {id}"));
        let parts = selector_ids(&graph["parts"], |p| selector_where_holds(p, &view["where"]));
        let links = selector_ids(&graph["links"], |l| {
            let end = |k: &str| l[k].as_str().is_some_and(|e| parts.contains(e));
            end("from")
                && end("to")
                && selector_carries_holds(l["carries"].as_str(), &view["carries"])
        });
        let boxes = selector_ids(&scene["boxes"], |b| b["ghost"] != true);
        let edges = selector_ids(&scene["edges"], |_| true);
        assert_eq!(boxes, parts, "{rel}: the boxes are the parts where selects");
        assert_eq!(
            edges, links,
            "{rel}: the edges are the links the view selects"
        );
        assert!(
            selector_ids(&scene["boxes"], |b| b["ghost"] == true).is_empty(),
            "{rel}: a part left out is no ghost"
        );
        dropped_parts += graph["parts"].as_array().unwrap().len() - parts.len();
        dropped_links += selector_ids(&graph["links"], |l| {
            let end = |k: &str| l[k].as_str().is_some_and(|e| parts.contains(e));
            end("from") && end("to")
        })
        .len()
            - links.len();
        shown_links += links.len();
        assert!(
            svg_of_view(&html, id).contains("<svg"),
            "{rel}: the page draws {id}"
        );
        pages += 1;
    }
    assert!(pages >= 5, "{pages} harbor pages");
    assert!(shown_links >= 2, "the view draws links: {shown_links}");
    assert!(dropped_parts >= 1, "where leaves parts out");
    assert!(
        dropped_links >= 1,
        "the pattern leaves out a link whose ends are both shown"
    );
}

#[test]
fn view_where_region_drill_down_on_the_page_holds_only_selected_members() {
    let dir = packs()
        .into_iter()
        .find(|d| d.ends_with("harbor"))
        .expect("the harbor fixture");
    let (mut manifest, k, view) = selector_view(&dir);
    let id = view["id"].as_str().unwrap().to_string();
    // The same view with `collapse: all`, from a copy of the manifest outside the tree.
    manifest["documents"][0]["views"][k]["collapse"] = Value::from("all");
    let root = scratch("selector-region");
    let copy = root.join("harbor.yaml");
    std::fs::write(&copy, serde_yaml_ng::to_string(&manifest).unwrap()).unwrap();
    let state = root.join("state");
    let out = root.join("pages");
    assert_eq!(trust_with(&state, &dir, &copy).status.code(), Some(0));
    let run = render_with(&state, &dir, &copy, &out, &[]);
    assert_eq!(run.status.code(), Some(0), "{run:?}");
    let mut regions = 0;
    // The document pages, not their focus pages below `plan/<stem>/focus/` (story:focus-pages).
    for rel in files(&out)
        .into_iter()
        .filter(|f| f.starts_with("plan/") && f.matches('/').count() == 1)
    {
        let html = std::fs::read_to_string(out.join(&rel)).unwrap();
        let data = page_data(&html);
        let graph = &data["graph"];
        let scenes = data["scenes"].as_array().unwrap();
        let scene = scenes.iter().find(|s| s["view"]["id"] == id).unwrap();
        for b in scene["boxes"].as_array().unwrap() {
            let Some(c) = b.get("collapsed") else {
                continue;
            };
            let region = b["id"].as_str().unwrap();
            let inside = parts_inside(graph, region);
            let selected: std::collections::BTreeSet<String> = graph["parts"]
                .as_array()
                .unwrap()
                .iter()
                .filter(|p| inside.iter().any(|i| p["id"] == i.as_str()))
                .filter(|p| selector_where_holds(p, &view["where"]))
                .map(|p| p["id"].as_str().unwrap().to_string())
                .collect();
            assert!(
                selected.len() < inside.len(),
                "{rel}: where leaves a part of {region} out"
            );
            assert_eq!(c["parts"].as_u64(), Some(selected.len() as u64), "{rel}");
            let drill = format!("{id}/{region}");
            let inner = scenes
                .iter()
                .find(|s| s["view"]["id"] == drill.as_str())
                .unwrap_or_else(|| panic!("{rel}: a scene {drill}"));
            let mut want = selected.clone();
            want.insert(region.to_string());
            assert_eq!(
                selector_ids(&inner["boxes"], |b| b["ghost"] != true),
                want,
                "{rel}: {drill} draws the region and its selected parts only"
            );
            regions += 1;
        }
    }
    assert!(regions >= 1, "a region of the view drawn collapsed");
}

/// The view of layout `matrix` in a fixture manifest: the index of its class and the view.
fn matrix_view(manifest: &Value) -> Option<(usize, Value)> {
    manifest["documents"]
        .as_array()?
        .iter()
        .enumerate()
        .find_map(|(c, class)| {
            class["views"]
                .as_array()?
                .iter()
                .find(|v| v["layout"] == "matrix")
                .map(|v| (c, v.clone()))
        })
}

/// The ids of the heads of a matrix under `key` (`targets`, `callers`, `parts`).
fn matrix_heads(matrix: &Value, key: &str) -> Vec<String> {
    matrix[key]
        .as_array()
        .unwrap_or_else(|| panic!("the matrix has {key}"))
        .iter()
        .map(|h| h["id"].as_str().unwrap().to_string())
        .collect()
}

/// Whether the heads of one block are next to each other.
fn matrix_grouped(heads: &Value) -> bool {
    let mut seen: Vec<Value> = Vec::new();
    for h in heads.as_array().unwrap() {
        let block = h.get("block").cloned().unwrap_or(Value::Null);
        if seen.last() != Some(&block) {
            if seen.contains(&block) {
                return false;
            }
            seen.push(block);
        }
    }
    true
}

fn matrix_esc(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

#[test]
fn matrix_fixture_view_page_holds_targets_callers_cells_and_the_rest() {
    let mut in_cell = 0;
    for dir in packs() {
        let name = dir.file_name().unwrap().to_string_lossy().into_owned();
        let text = std::fs::read_to_string(manifest_of(&dir)).unwrap();
        let manifest: Value = serde_yaml_ng::from_str(&text).unwrap();
        let (c, view) =
            matrix_view(&manifest).unwrap_or_else(|| panic!("{name}: a view of layout matrix"));
        assert_eq!(view["targets"]["in_degree"], 2, "{name}");
        for key in ["blocks", "carries", "where", "collapse"] {
            assert!(
                view.get(key).is_none(),
                "{name}: the view shows every part and link, as this test counts them"
            );
        }
        let n = 2;
        let id = view["id"].as_str().unwrap().to_string();
        let class = manifest["documents"][c]["class"]
            .as_str()
            .unwrap()
            .to_string();
        let vocabulary = manifest["presentation"]["vocabulary"].clone();
        let word = |carries: Option<&str>| match carries {
            Some(w) => vocabulary
                .get(w)
                .and_then(Value::as_str)
                .unwrap_or(w)
                .to_string(),
            None => String::from("?"),
        };
        let state = scratch(&format!("matrix-state-{name}"));
        let out = scratch(&format!("matrix-pages-{name}"));
        trust(&state, &dir);
        assert_eq!(render(&state, &dir, &out, &[]).status.code(), Some(0));
        let mut with_targets = 0;
        for rel in files(&out)
            .into_iter()
            .filter(|f| f.starts_with(&format!("{class}/")) && f.matches('/').count() == 1)
        {
            let html = std::fs::read_to_string(out.join(&rel)).unwrap();
            let data = page_data(&html);
            let graph = &data["graph"];
            let scene = data["scenes"]
                .as_array()
                .unwrap()
                .iter()
                .find(|s| s["view"]["id"] == id.as_str())
                .unwrap_or_else(|| panic!("{rel}: the view {id}"));
            assert_eq!(scene["view"]["layout"], "matrix", "{rel}");
            let m = &scene["matrix"];
            let parts: Vec<&str> = graph["parts"]
                .as_array()
                .unwrap()
                .iter()
                .map(|p| p["id"].as_str().unwrap())
                .collect();
            let links = graph["links"].as_array().unwrap();
            let mut degree: std::collections::BTreeMap<&str, usize> = Default::default();
            for l in links {
                if let Some(to) = l["to"].as_str() {
                    *degree.entry(to).or_default() += 1;
                }
            }
            let targets: std::collections::BTreeSet<&str> = parts
                .iter()
                .copied()
                .filter(|p| degree.get(p).copied().unwrap_or(0) >= n)
                .collect();
            let in_matrix = |l: &Value| {
                l["from"].as_str().is_some_and(|f| parts.contains(&f))
                    && l["to"].as_str().is_some_and(|t| targets.contains(t))
            };
            let callers: std::collections::BTreeSet<&str> = links
                .iter()
                .filter(|l| in_matrix(l))
                .map(|l| l["from"].as_str().unwrap())
                .collect();
            let mut want: std::collections::BTreeMap<(String, String), Vec<String>> =
                Default::default();
            for l in links.iter().filter(|l| in_matrix(l)) {
                let names = want
                    .entry((
                        l["from"].as_str().unwrap().to_string(),
                        l["to"].as_str().unwrap().to_string(),
                    ))
                    .or_default();
                names.push(word(l["carries"].as_str()));
                names.sort();
                names.dedup();
            }

            let got_targets = matrix_heads(m, "targets");
            assert_eq!(got_targets.len(), targets.len(), "{rel}: one column each");
            assert_eq!(
                got_targets
                    .iter()
                    .map(String::as_str)
                    .collect::<std::collections::BTreeSet<_>>(),
                targets,
                "{rel}: a column per part with {n} incoming links or more"
            );
            let got_callers = matrix_heads(m, "callers");
            assert_eq!(got_callers.len(), callers.len(), "{rel}: one row each");
            assert_eq!(
                got_callers
                    .iter()
                    .map(String::as_str)
                    .collect::<std::collections::BTreeSet<_>>(),
                callers,
                "{rel}: a row per caller of a target"
            );
            assert!(matrix_grouped(&m["targets"]), "{rel}: columns by block");
            assert!(matrix_grouped(&m["callers"]), "{rel}: rows by block");
            let got: std::collections::BTreeMap<(String, String), Vec<String>> = m["cells"]
                .as_array()
                .unwrap()
                .iter()
                .map(|cell| {
                    (
                        (
                            cell["caller"].as_str().unwrap().to_string(),
                            cell["target"].as_str().unwrap().to_string(),
                        ),
                        cell["names"]
                            .as_array()
                            .unwrap()
                            .iter()
                            .map(|n| n.as_str().unwrap().to_string())
                            .collect(),
                    )
                })
                .collect();
            assert_eq!(got, want, "{rel}: the link names in the cells, sorted");
            let others: Vec<&str> = links
                .iter()
                .filter(|l| !in_matrix(l))
                .map(|l| l["id"].as_str().unwrap())
                .collect();
            let listed: Vec<&str> = m["links"]
                .as_array()
                .unwrap()
                .iter()
                .map(|l| l["id"].as_str().unwrap())
                .collect();
            assert_eq!(listed, others, "{rel}: every other link is listed");
            let rest: Vec<&str> = parts
                .iter()
                .copied()
                .filter(|p| !targets.contains(p) && !callers.contains(p))
                .collect();
            assert_eq!(
                matrix_heads(m, "parts"),
                rest,
                "{rel}: every other part is listed"
            );

            let section = svg_of_view(&html, &id);
            assert!(!section.contains("class=\"scene\""), "{rel}: no drawing");
            let table_end = section
                .find("<table class=\"matrix\"")
                .map(|s| s + section[s..].find("</table>").unwrap());
            assert_eq!(
                table_end.is_some(),
                !targets.is_empty(),
                "{rel}: a table when the view has a target"
            );
            let (table, below) = section.split_at(table_end.unwrap_or(0));
            assert_eq!(
                section.matches("<th scope=\"col\"").count(),
                targets.len(),
                "{rel}: a column head per target"
            );
            assert_eq!(
                section.matches("<th scope=\"row\"").count(),
                callers.len(),
                "{rel}: a row head per caller"
            );
            for l in &others {
                assert!(
                    below.contains(&format!("<code>{}</code>", matrix_esc(l))),
                    "{rel}: {l} is listed below the matrix"
                );
            }
            for f in data["findings"].as_array().unwrap() {
                let number = f["n"].as_u64().unwrap();
                let Some(link) = f["subject"].as_str().unwrap().strip_prefix("link:") else {
                    continue;
                };
                let Some(l) = links.iter().find(|l| l["id"] == link) else {
                    continue;
                };
                assert!(
                    f["drawn_in"]
                        .as_array()
                        .unwrap()
                        .iter()
                        .any(|v| v == id.as_str()),
                    "{rel}: finding {number} is drawn in {id}"
                );
                if !in_matrix(l) {
                    let entry = m["links"]
                        .as_array()
                        .unwrap()
                        .iter()
                        .find(|x| x["id"] == link)
                        .unwrap();
                    assert!(
                        entry["findings"]
                            .as_array()
                            .unwrap()
                            .iter()
                            .any(|x| x == number),
                        "{rel}: finding {number} is marked on its listed link"
                    );
                    continue;
                }
                let cell = m["cells"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .find(|x| x["caller"] == l["from"] && x["target"] == l["to"])
                    .unwrap();
                assert!(
                    cell["findings"]
                        .as_array()
                        .unwrap()
                        .iter()
                        .any(|x| x == number),
                    "{rel}: finding {number} is marked in its cell"
                );
                assert!(
                    table.contains(&format!("href=\"#finding-{number}\"")),
                    "{rel}: the cell links finding {number}"
                );
                in_cell += 1;
            }
            if !targets.is_empty() {
                with_targets += 1;
            }
        }
        assert!(
            with_targets >= 1,
            "{name}: a document whose matrix has a target"
        );
    }
    assert!(in_cell >= 1, "a finding on a link is marked in its cell");
}

#[test]
fn matrix_collapsed_head_links_the_view_of_its_parts() {
    let dir = packs()
        .into_iter()
        .find(|d| d.ends_with("harbor"))
        .expect("the harbor fixture");
    let text = std::fs::read_to_string(manifest_of(&dir)).unwrap();
    let mut manifest: Value = serde_yaml_ng::from_str(&text).unwrap();
    let (c, view) = matrix_view(&manifest).expect("a view of layout matrix");
    let views = manifest["documents"][c]["views"].as_array().unwrap();
    let k = views.iter().position(|v| v["id"] == view["id"]).unwrap();
    // The collapse of a view of the manifest that collapses regions by block: no word of a pack.
    let collapse = views
        .iter()
        .find_map(|v| v["collapse"].get("blocks").map(|_| v["collapse"].clone()))
        .expect("a view that collapses regions by block");
    manifest["documents"][c]["views"][k]["collapse"] = collapse;
    let root = scratch("matrix-collapsed");
    let changed = root.join("harbor.yaml");
    std::fs::write(&changed, serde_yaml_ng::to_string(&manifest).unwrap()).unwrap();
    let state = root.join("state");
    let out = root.join("pages");
    assert_eq!(trust_with(&state, &dir, &changed).status.code(), Some(0));
    let run = render_with(&state, &dir, &changed, &out, &[]);
    assert_eq!(run.status.code(), Some(0), "{run:?}");
    let id = view["id"].as_str().unwrap();
    let mut heads = 0;
    let mut rolled = 0;
    for rel in files(&out).into_iter().filter(|f| f != "index.html") {
        let html = std::fs::read_to_string(out.join(&rel)).unwrap();
        let data = page_data(&html);
        let scenes = data["scenes"].as_array().unwrap();
        let Some(scene) = scenes.iter().find(|s| s["view"]["id"] == id) else {
            continue;
        };
        let m = &scene["matrix"];
        let section = svg_of_view(&html, id);
        for key in ["targets", "callers", "parts"] {
            for h in m[key].as_array().unwrap() {
                let Some(collapsed) = h.get("collapsed") else {
                    continue;
                };
                let drill = collapsed["view"].as_str().unwrap();
                assert_eq!(drill, format!("{id}/{}", h["id"].as_str().unwrap()));
                assert!(
                    section.contains(&format!("<a href=\"#view-{drill}\">")),
                    "{rel}: the head of {} links its view",
                    h["id"]
                );
                let inner = scenes
                    .iter()
                    .find(|s| s["view"]["id"] == drill)
                    .unwrap_or_else(|| panic!("{rel}: the page draws {drill}"));
                assert_eq!(inner["view"]["layout"], "matrix", "{rel}: {drill}");
                heads += 1;
            }
        }
        for entry in m["cells"]
            .as_array()
            .unwrap()
            .iter()
            .chain(m["links"].as_array().unwrap())
        {
            let Some(count) = entry["count"].as_u64() else {
                continue;
            };
            let links = entry["links"].as_array().unwrap();
            assert_eq!(links.len() as u64, count, "{rel}: {entry}");
            if count >= 2 {
                let text = entry.to_string();
                assert!(text.contains(&format!("×{count}")), "{rel}: {entry}");
                rolled += 1;
            }
        }
    }
    assert!(heads >= 2, "{heads} collapsed heads");
    assert!(rolled >= 1, "a rolled-up link of two or more");
}

// --- blocks.field ---

/// A copy of a fixture pack's manifest under a scratch directory, with its `blocks` changed by
/// `change`; the path of the copy. The pack directory stays the fixture's.
fn manifest_with_blocks(dir: &Path, name: &str, change: impl FnOnce(&mut Value)) -> PathBuf {
    let text = std::fs::read_to_string(manifest_of(dir)).unwrap();
    let mut value: Value = serde_yaml_ng::from_str(&text).unwrap();
    change(&mut value["blocks"]);
    let path = scratch(name).join("manifest.yaml");
    std::fs::write(&path, serde_yaml_ng::to_string(&value).unwrap()).unwrap();
    path
}

/// `metaspec pack words` of a fixture pack with the manifest `manifest`: its exit code and lines.
fn words_with(dir: &Path, manifest: &Path) -> (Option<i32>, String) {
    let out = metaspec(&[
        OsStr::new("pack"),
        "words".as_ref(),
        "--manifest".as_ref(),
        manifest.as_os_str(),
        "--pack".as_ref(),
        dir.as_os_str(),
    ]);
    (out.status.code(), String::from_utf8(out.stdout).unwrap())
}

/// For each fixture pack: the words with `field: zz_field_a` and the alias `zz_word_a` of the
/// pack's first block. `scratch_name` is the calling test's own scratch name: nextest runs each
/// test in its own process at the same time, so two tests sharing one directory would remove
/// each other's files.
fn words_with_field_alias(scratch_name: &str) -> Vec<(PathBuf, String)> {
    packs()
        .into_iter()
        .map(|dir| {
            let (_, plain) = words_with(&dir, &manifest_of(&dir));
            let first = plain
                .lines()
                .find_map(|l| l.strip_prefix("block "))
                .expect("a block word")
                .to_string();
            let name = dir.file_name().unwrap().to_string_lossy().into_owned();
            let manifest = manifest_with_blocks(&dir, &format!("{scratch_name}-{name}"), |b| {
                b["field"] = Value::from("zz_field_a");
                b["aliases"] = serde_json::json!({ "zz_word_a": first });
            });
            let (code, text) = words_with(&dir, &manifest);
            assert_eq!(code, Some(0), "{name}: {text}");
            (dir, text)
        })
        .collect()
}

#[test]
fn block_field_pack_words_lists_the_alias_keys() {
    for (dir, text) in words_with_field_alias("block-field-words-alias-keys") {
        assert!(
            text.lines().any(|l| l == "block zz_word_a"),
            "{}: {text}",
            dir.display()
        );
    }
}

#[test]
fn block_field_pack_words_does_not_list_the_field_name() {
    for (dir, text) in words_with_field_alias("block-field-words-no-field-name") {
        assert!(
            !text.lines().any(|l| l.contains("zz_field_a")),
            "{}: {text}",
            dir.display()
        );
    }
}

#[test]
fn block_field_pack_words_equal_the_baseline() {
    for dir in packs() {
        let name = dir.file_name().unwrap().to_string_lossy().into_owned();
        let want =
            std::fs::read_to_string(repo().join(format!("fixtures/expected/{name}/words.txt")))
                .unwrap();
        let (code, text) = words_with(&dir, &manifest_of(&dir));
        assert_eq!(code, Some(0), "{name}");
        assert!(
            text == want,
            "{name}: the words differ from words.txt:\n{text}"
        );
    }
}

#[test]
fn block_field_pack_check_refuses_an_empty_list() {
    for dir in packs() {
        let name = dir.file_name().unwrap().to_string_lossy().into_owned();
        let manifest = manifest_with_blocks(&dir, &format!("block-field-empty-{name}"), |b| {
            b["field"] = serde_json::json!([]);
        });
        let out = metaspec(&[
            OsStr::new("pack"),
            "check".as_ref(),
            "--manifest".as_ref(),
            manifest.as_os_str(),
            "--pack".as_ref(),
            dir.as_os_str(),
        ]);
        let said = format!(
            "{}{}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        );
        assert_eq!(out.status.code(), Some(1), "{name}: {said}");
        assert!(said.contains("manifest_invalid"), "{name}: {said}");
        assert!(said.contains("/blocks/field"), "{name}: {said}");
    }
}
