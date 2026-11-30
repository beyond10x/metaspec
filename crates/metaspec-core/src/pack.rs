//! Loading a pack: the manifest, the compiled blocks with their layers, the KPI catalogue and
//! the documents of each class. Nothing of the pack is executed; the blocks are compiled with
//! `ess specify compile`.

use crate::manifest::{self, DocumentClass, Expect, Manifest, Shape, Visibility};
use crate::paths::{relative_inside, resolved_inside, shown};
use crate::report::{ClassRow, Counts, FORMAT, Issue, LayerRow, Report, ToolRow, ToolState};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::process::Command;

/// The layer of a block: the number and the name of its directory, `<number>-<name>`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Layer {
    pub number: u32,
    pub name: String,
}

/// One block: a domain of the compiled system.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Block {
    /// The domain name without the manifest's `strip_prefix`.
    pub name: String,
    pub domain: String,
    pub layer: Option<Layer>,
}

/// One document of a class.
#[derive(Debug, Clone)]
pub struct Document {
    /// The path relative to the pack, with forward slashes.
    pub path: String,
    /// The document, or `None` when it is no YAML document.
    pub value: Option<Value>,
    /// `sha256:` and the SHA-256 of the file's bytes as read ([`crate::search::result::digest`]),
    /// the digest a part names to nest the document (D460); `None` when the file cannot be read.
    pub digest: Option<String>,
}

/// A loaded pack.
#[derive(Debug, Clone)]
pub struct Pack {
    /// The pack directory, resolved.
    pub root: PathBuf,
    /// The base pack the manifest inherits sections from, when it does.
    pub base: Option<Base>,
    /// The manifest, with the sections it inherits filled in.
    pub manifest: Manifest,
    /// The compiled system, `ess specify compile --format json`.
    pub model: Value,
    /// The blocks in the order of the system's specification list.
    pub blocks: Vec<Block>,
    /// The contract blocks of `blocks.contracts`, by name: one per stem of a YAML file under its
    /// directory that names no block of `blocks`, in the layer the manifest gives (its domain is
    /// its name). A part whose block is one of them is drawn in it; no page, count or KPI of the
    /// blocks reads them.
    pub contracts: Vec<Block>,
    /// The rows of the KPI catalogues, those of each `kpis.path` in order.
    pub kpis: Vec<Value>,
    /// The documents of each class, in the order of `manifest.documents`.
    pub documents: Vec<Vec<Document>>,
}

impl Pack {
    /// The directory `blocks.path` is read in: the base's when the blocks are inherited.
    pub fn blocks_root(&self) -> &Path {
        self.root_of(|i| i.blocks)
    }

    /// The directory every `kpis.path` is read in: the base's when the catalogues are inherited.
    pub fn kpis_root(&self) -> &Path {
        self.root_of(|i| i.kpis)
    }

    /// The directory the tool runs in and its `tool.run` is read in: the base's when the tool is
    /// inherited.
    pub fn tool_root(&self) -> &Path {
        self.root_of(|i| i.tool)
    }

    /// The name of the first document class that holds the document at `path` (relative to the
    /// pack, with forward slashes); none when no class reads it.
    pub fn class_of(&self, path: &str) -> Option<&str> {
        self.manifest
            .documents
            .iter()
            .zip(&self.documents)
            .find(|(_, documents)| documents.iter().any(|d| d.path == path))
            .map(|(class, _)| class.class.as_str())
    }

    fn root_of(&self, inherited: fn(&Inherited) -> bool) -> &Path {
        match &self.base {
            Some(base) if inherited(&base.inherited) => &base.root,
            _ => &self.root,
        }
    }
}

/// Compiles an ESS system with the `ess` program on PATH and returns its JSON. `ess` runs in the
/// blocks directory with `--path .`, as ess asks: there a release that dispatches hands the run
/// to the release the blocks' `ess-inputs.yaml` pins, where from a directory above it refuses.
pub fn ess_compile(blocks: &Path) -> Result<Value, String> {
    let output = Command::new("ess")
        .args(["specify", "compile", "--path", ".", "--format", "json"])
        .current_dir(blocks)
        .output()
        .map_err(|error| format!("ess cannot be started: {error}"))?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        let first = stderr.lines().take(20).collect::<Vec<_>>().join("\n");
        return Err(format!("ess specify compile refused the blocks:\n{first}"));
    }
    serde_json::from_slice(&output.stdout)
        .map_err(|error| format!("ess specify compile printed no JSON: {error}"))
}

/// Reads and parses the manifest at `path`.
pub fn read_manifest(path: &Path) -> Result<Manifest, Vec<Issue>> {
    let text = std::fs::read_to_string(path).map_err(|error| {
        vec![Issue::new(
            "manifest_unreadable",
            "manifest",
            format!("the manifest cannot be read: {error}"),
        )]
    })?;
    manifest::parse(&text)
}

/// Reads the manifest of a pack metaspec knows (`packs/<name>.yaml`, see [`crate::known`]).
/// `None` when metaspec knows no pack of that name.
pub fn known_manifest(name: &str) -> Option<Result<Manifest, Vec<Issue>>> {
    crate::known::manifest(name).map(manifest::parse)
}

/// Loads the pack in `dir` with the manifest at `manifest`. The manifest is metaspec's; it lies
/// outside the pack.
pub fn load(
    dir: &Path,
    manifest: &Path,
    compile: &dyn Fn(&Path) -> Result<Value, String>,
) -> (Report, Option<Pack>) {
    match read_manifest(manifest) {
        Ok(manifest) => load_with(dir, manifest, compile),
        Err(errors) => (Report::refused(errors, Vec::new()), None),
    }
}

/// Where the pack a manifest `extends` is: its manifest, a file given at run time (`--extends`)
/// or else the pack metaspec knows by that name, and its directory (`--base-pack`).
#[derive(Debug, Clone, Copy, Default)]
pub struct BaseArgs<'a> {
    pub manifest: Option<&'a Path>,
    pub dir: Option<&'a Path>,
}

/// The sections a manifest with `extends` leaves out and takes from its base pack. `documents`
/// and `presentation` are never inherited.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Inherited {
    pub blocks: bool,
    pub kpis: bool,
    pub tool: bool,
}

impl Inherited {
    /// The names of the inherited sections, in the order of the manifest.
    pub fn names(&self) -> Vec<&'static str> {
        [
            (self.blocks, "blocks"),
            (self.kpis, "kpis"),
            (self.tool, "tool"),
        ]
        .into_iter()
        .filter_map(|(on, name)| on.then_some(name))
        .collect()
    }

    pub fn any(&self) -> bool {
        self.blocks || self.kpis || self.tool
    }
}

/// The base pack a loaded pack inherits sections from: its name, its directory (resolved), and
/// which sections.
#[derive(Debug, Clone)]
pub struct Base {
    pub pack: String,
    pub root: PathBuf,
    pub inherited: Inherited,
}

/// A manifest with the sections it inherits filled in from its base.
#[derive(Debug, Clone)]
pub struct Inheritance {
    pub manifest: Manifest,
    /// The base, when the manifest inherits a section.
    pub base: Option<Base>,
    /// What metaspec says about `extends` that does not refuse the pack.
    pub warnings: Vec<Issue>,
}

/// The manifest of the pack a manifest `extends`: the file given at run time, which must be the
/// manifest of that pack, or else the pack metaspec knows by that name. `None` for a manifest
/// without `extends`.
pub fn base_manifest(manifest: &Manifest, given: Option<&Path>) -> Option<Result<Manifest, Issue>> {
    let name = manifest.extends.as_ref()?;
    let subject = format!("extends:{name}");
    let read = match given {
        Some(path) => Some(read_manifest(path)),
        None => known_manifest(name),
    };
    Some(match read {
        None => Err(Issue::new(
            "extends_not_found",
            &subject,
            format!(
                "metaspec knows no pack {name} (packs/) and no manifest of it is given (--extends)"
            ),
        )),
        Some(Ok(other)) if other.pack != *name => Err(Issue::new(
            "extends_other_pack",
            &subject,
            format!(
                "the manifest given for {name} is the manifest of {}",
                other.pack
            ),
        )),
        Some(Ok(found)) => Ok(found),
        Some(Err(errors)) => Err(Issue::new(
            "extends_unreadable",
            &subject,
            format!(
                "the manifest of {name} is refused: {}",
                errors
                    .iter()
                    .map(|e| e.message.as_str())
                    .collect::<Vec<_>>()
                    .join("; ")
            ),
        )),
    })
}

/// Fills in the sections a manifest with `extends` leaves out (`blocks`, `kpis`, `tool`) from
/// the manifest of its base pack (see [`base_manifest`]), whose paths are read in the base's
/// directory `base.dir`.
///
/// - A manifest that writes its own `blocks` and is given no base directory inherits nothing
///   and loads as before; with a base directory its omitted `kpis` and `tool` are the base's.
/// - A manifest that leaves out `blocks` needs the base directory (`base_pack_missing`).
/// - A base that cannot be read is a warning when the manifest has its own `blocks`, and
///   refuses it when it leaves them out.
/// - A base that itself extends a pack refuses a manifest that inherits a section
///   (`extends_chain`).
/// - A base directory given to a manifest without `extends` is a warning (`base_pack_unused`).
///
/// An inherited tool carries the canonical base directory ([`crate::manifest::Tool::base_dir`]),
/// so its digest, and the trust of it, covers the directory the tool runs in.
pub fn inherit(manifest: Manifest, base: BaseArgs) -> Result<Inheritance, Vec<Issue>> {
    let alone = |manifest, warnings| {
        Ok(Inheritance {
            manifest,
            base: None,
            warnings,
        })
    };
    let Some(found) = base_manifest(&manifest, base.manifest) else {
        let warnings = match base.dir {
            Some(dir) => vec![Issue::new(
                "base_pack_unused",
                "manifest",
                format!(
                    "--base-pack {} is given, but the manifest extends no pack; nothing is read there",
                    dir.display()
                ),
            )],
            None => Vec::new(),
        };
        return alone(manifest, warnings);
    };
    let name = manifest.extends.clone().unwrap_or_default();
    let subject = format!("extends:{name}");
    let found = match found {
        Ok(found) => found,
        Err(issue) if manifest.blocks.is_some() => return alone(manifest, vec![issue]),
        Err(issue) => return Err(vec![issue]),
    };
    // Own blocks and no base directory: nothing is inherited, as before inheritance.
    if manifest.blocks.is_some() && base.dir.is_none() {
        return alone(manifest, Vec::new());
    }
    let inherited = Inherited {
        blocks: manifest.blocks.is_none(),
        kpis: manifest.kpis.is_none() && found.kpis.is_some(),
        tool: manifest.tool.is_none() && found.tool.is_some(),
    };
    if !inherited.any() {
        return alone(manifest, Vec::new());
    }
    if let Some(other) = &found.extends {
        return Err(vec![Issue::new(
            "extends_chain",
            &subject,
            format!(
                "the pack {name} extends {other} itself; metaspec reads one base pack, not a chain"
            ),
        )]);
    }
    let sections = inherited.names().join(", ");
    let Some(dir) = base.dir else {
        return Err(vec![Issue::new(
            "base_pack_missing",
            &subject,
            format!(
                "the manifest inherits {sections} from {name}; give the directory of {name} with --base-pack <DIR>"
            ),
        )]);
    };
    let root = match dir.canonicalize() {
        Ok(root) if root.is_dir() => root,
        _ => {
            return Err(vec![Issue::new(
                "base_pack_missing",
                &subject,
                format!(
                    "the directory of {name} that --base-pack gives does not exist; the manifest inherits {sections} from it"
                ),
            )]);
        }
    };
    let mut manifest = manifest;
    if inherited.blocks {
        manifest.blocks = found.blocks;
    }
    // The counts are the base's when the manifest declares neither kpis nor counts, whether or
    // not the base names a catalogue.
    if manifest.kpis.is_none() && manifest.counts.is_empty() {
        manifest.counts = found.counts;
    }
    if inherited.kpis {
        manifest.kpis = found.kpis;
    }
    if inherited.tool {
        manifest.tool = found.tool.map(|mut tool| {
            tool.base_dir = Some(root.to_string_lossy().into_owned());
            tool
        });
        // The sequences of the manifest bind to fields of the tool it inherits (D243).
        let unbound = crate::manifest::binding_issues(&manifest);
        if !unbound.is_empty() {
            return Err(unbound);
        }
    }
    Ok(Inheritance {
        manifest,
        base: Some(Base {
            pack: name,
            root,
            inherited,
        }),
        warnings: Vec::new(),
    })
}

/// Loads the pack in `dir` with a manifest already read. A manifest with `extends` resolves its
/// base as [`load_extending`] does without a base given: by the name of a pack metaspec knows,
/// and with no directory to inherit from.
pub fn load_with(
    dir: &Path,
    manifest: Manifest,
    compile: &dyn Fn(&Path) -> Result<Value, String>,
) -> (Report, Option<Pack>) {
    load_extending(dir, manifest, BaseArgs::default(), compile)
}

/// Loads the pack in `dir` with a manifest already read and, when it `extends` a pack, the
/// sections it inherits from that pack (see [`inherit`]). What metaspec says about `extends` is
/// added to the warnings.
pub fn load_extending(
    dir: &Path,
    manifest: Manifest,
    base: BaseArgs,
    compile: &dyn Fn(&Path) -> Result<Value, String>,
) -> (Report, Option<Pack>) {
    match inherit(manifest, base) {
        Ok(inheritance) => {
            let (mut report, pack) =
                load_inherited(dir, inheritance.manifest, inheritance.base, compile);
            report.warnings.extend(inheritance.warnings);
            (report, pack)
        }
        Err(errors) => (Report::refused(errors, Vec::new()), None),
    }
}

/// Where the paths of one section are read: a pack directory, and in a pack with a base the
/// words a refusal of such a path ends with, which name the pack.
struct Place<'a> {
    root: &'a Path,
    label: &'a Option<String>,
}

impl Place<'_> {
    /// `issue`, its message ending with the pack the path was in when a base is in play.
    fn name(&self, mut issue: Issue) -> Issue {
        if let Some(label) = self.label {
            issue.message = format!("{} ({label})", issue.message);
        }
        issue
    }
}

fn load_inherited(
    dir: &Path,
    manifest: Manifest,
    base: Option<Base>,
    compile: &dyn Fn(&Path) -> Result<Value, String>,
) -> (Report, Option<Pack>) {
    let mut errors = Vec::new();
    let mut warnings = Vec::new();

    let root = match dir.canonicalize() {
        Ok(root) if root.is_dir() => root,
        _ => {
            errors.push(Issue::new(
                "pack_missing",
                "manifest",
                "the pack directory does not exist",
            ));
            return (Report::refused(errors, warnings), None);
        }
    };
    let Some(blocks_spec) = manifest.blocks.clone() else {
        errors.push(Issue::new(
            "manifest_invalid",
            "manifest",
            "the manifest names no `blocks` and inherits none",
        ));
        return (Report::refused(errors, warnings), None);
    };

    // Where each section is read: its own pack, or the base it is inherited from.
    let own_label = base
        .as_ref()
        .map(|_| format!("a path of the pack {}", manifest.pack));
    let base_label = base
        .as_ref()
        .map(|b| format!("a path of the base pack {}, read in --base-pack", b.pack));
    let own = Place {
        root: &root,
        label: &own_label,
    };
    let place = |inherited: fn(&Inherited) -> bool| match &base {
        Some(b) if inherited(&b.inherited) => Place {
            root: &b.root,
            label: &base_label,
        },
        _ => Place {
            root: &root,
            label: &own_label,
        },
    };
    let blocks_place = place(|i| i.blocks);
    let kpis_place = place(|i| i.kpis);
    let tool_place = place(|i| i.tool);

    // Every path the manifest names, before anything is read.
    let mut named = vec![(blocks_spec.path.clone(), &blocks_place)];
    named.extend(
        manifest
            .kpis
            .iter()
            .flat_map(|k| k.path.iter())
            .map(|p| (p.clone(), &kpis_place)),
    );
    for class in &manifest.documents {
        named.extend(class.paths.iter().map(|p| (p.clone(), &own)));
        named.extend(class.exclude.iter().map(|p| (p.clone(), &own)));
    }
    if let Some(program) = manifest.tool.as_ref().and_then(|t| t.run.first())
        && program.contains('/')
    {
        named.push((program.clone(), &tool_place));
    }
    for (text, place) in &named {
        if let Err(why) = relative_inside(text) {
            errors.push(place.name(Issue::new(
                "path_leaves_pack",
                format!("path:{text}"),
                format!("refused: {why}"),
            )));
        }
    }
    let mut classes = BTreeSet::new();
    for class in &manifest.documents {
        if !classes.insert(class.class.as_str()) {
            errors.push(Issue::new(
                "class_duplicate",
                format!("class:{}", class.class),
                "two document classes have this name",
            ));
        }
    }
    errors.extend(crate::links::issues(&manifest));
    if !errors.is_empty() {
        return (Report::refused(errors, warnings), None);
    }

    // The blocks.
    let blocks_dir = match resolve(blocks_place.root, &blocks_spec.path) {
        Ok(path) if path.is_dir() => path,
        Ok(_) => {
            errors.push(blocks_place.name(Issue::new(
                "blocks_missing",
                format!("path:{}", blocks_spec.path),
                "blocks.path is no directory",
            )));
            return (Report::refused(errors, warnings), None);
        }
        Err(issue) => {
            errors.push(blocks_place.name(issue));
            return (Report::refused(errors, warnings), None);
        }
    };
    let model = match compile(&blocks_dir) {
        Ok(model) => model,
        Err(why) => {
            errors.push(blocks_place.name(Issue::new(
                "blocks_refused",
                format!("path:{}", blocks_spec.path),
                why,
            )));
            return (Report::refused(errors, warnings), None);
        }
    };
    let blocks = match read_blocks(
        blocks_place.root,
        &blocks_dir,
        &blocks_spec,
        &model,
        &mut warnings,
    ) {
        Ok(blocks) => blocks,
        Err(issue) => {
            errors.push(blocks_place.name(issue));
            return (Report::refused(errors, warnings), None);
        }
    };
    let contracts = match &blocks_spec.contracts {
        None => Vec::new(),
        Some(spec) => match read_contracts(blocks_place.root, spec, &blocks) {
            Ok(contracts) => contracts,
            Err(issue) => {
                errors.push(blocks_place.name(issue));
                return (Report::refused(errors, warnings), None);
            }
        },
    };
    // The blocks a part, an alias, a view or a family may name: those of `blocks.path` and the
    // contract blocks. A KPI row names a planned block when its word is neither.
    let drawn: BTreeSet<&str> = blocks
        .iter()
        .chain(&contracts)
        .map(|b| b.name.as_str())
        .collect();
    let names: BTreeSet<&str> = blocks.iter().map(|b| b.name.as_str()).collect();

    // The aliases of a part's block word: each stands for a block, and none is a block itself.
    // A contract word may be a key: the alias wins, as the graph applies it first.
    for (word, block) in &blocks_spec.aliases {
        let subject = format!("alias:{word}");
        if names.contains(word.as_str()) {
            errors.push(Issue::new(
                "manifest_invalid",
                &subject,
                format!(
                    "blocks.aliases names {word}, which is a block of the pack; an alias is no block"
                ),
            ));
        } else if blocks.iter().any(|b| b.domain == *word) {
            errors.push(Issue::new(
                "manifest_invalid",
                &subject,
                format!(
                    "blocks.aliases names {word}, which is the domain of a block of the pack; an alias is no block"
                ),
            ));
        }
        if !drawn.contains(block.as_str()) {
            errors.push(Issue::new(
                "manifest_invalid",
                &subject,
                format!("blocks.aliases maps {word} to {block}, which the blocks do not have"),
            ));
        }
    }

    // The KPI catalogues: the rows of every path, in order.
    let mut kpis = Vec::new();
    let mut planned = BTreeSet::new();
    if let Some(spec) = &manifest.kpis {
        // One file named under two spellings is read once.
        let mut read = BTreeSet::new();
        for path in &spec.path {
            if let Ok(resolved) = resolve(kpis_place.root, path)
                && !read.insert(resolved)
            {
                continue;
            }
            match read_yaml(kpis_place.root, path) {
                Ok(Value::Object(catalogue)) => match catalogue.get("kpis") {
                    Some(Value::Array(rows)) => kpis.extend(rows.iter().cloned()),
                    _ => errors.push(kpis_place.name(Issue::new(
                        "kpis_unreadable",
                        format!("path:{path}"),
                        "the catalogue has no list `kpis`",
                    ))),
                },
                Ok(_) => errors.push(kpis_place.name(Issue::new(
                    "kpis_unreadable",
                    format!("path:{path}"),
                    "the catalogue is no mapping",
                ))),
                Err(issue) => errors.push(kpis_place.name(issue)),
            }
        }
        let mut seen = BTreeSet::new();
        for (index, row) in kpis.iter().enumerate() {
            let id = row.get("id").and_then(Value::as_str);
            let subject = match id {
                Some(id) => format!("kpi:{id}"),
                None => format!("kpi:#{index}"),
            };
            match id {
                None => warnings.push(Issue::new("kpi_without_id", &subject, "the row has no id")),
                Some(id) if !seen.insert(id.to_string()) => warnings.push(Issue::new(
                    "kpi_duplicate",
                    &subject,
                    "two rows have this id",
                )),
                Some(_) => {}
            }
            match row.get("block").and_then(Value::as_str) {
                None => warnings.push(Issue::new(
                    "kpi_without_block",
                    &subject,
                    "the row names no block",
                )),
                Some(block) if !drawn.contains(block) => {
                    planned.insert(block.to_string());
                }
                Some(_) => {}
            }
            if row.get(&spec.fields.measure).is_none() {
                warnings.push(Issue::new(
                    "kpi_without_measure",
                    &subject,
                    format!(
                        "the row has no field `{}`, which kpis.fields.measure names",
                        spec.fields.measure
                    ),
                ));
            }
        }
        // A count is no KPI: an id that is both enters no score, and the manifest says so.
        for id in manifest.counts.iter().filter(|id| seen.contains(*id)) {
            warnings.push(Issue::new(
                "count_is_kpi",
                format!("kpi:{id}"),
                "counts lists this id, which is a row of a KPI catalogue; it enters no score",
            ));
        }
    }

    // The words a view's `order` may name: the layer names of the blocks and contract blocks,
    // the family names and the fixed band words.
    let band_words: BTreeSet<&str> = blocks
        .iter()
        .chain(&contracts)
        .filter_map(|b| b.layer.as_ref().map(|l| l.name.as_str()))
        .chain(
            manifest
                .presentation
                .iter()
                .flat_map(|p| p.families.keys().map(String::as_str)),
        )
        .chain(crate::manifest::BAND_WORDS)
        .collect();

    // The documents.
    let mut documents = Vec::new();
    for class in &manifest.documents {
        match read_class(&root, class, &mut warnings) {
            Ok(found) => documents.push(found),
            Err(issue) => {
                errors.push(own.name(issue));
                documents.push(Vec::new());
            }
        }
        if let (Some(spec), Some(found)) = (&class.sequences, documents.last()) {
            sequence_warnings(&manifest, class, spec, found, &mut warnings);
        }
        for view in &class.views {
            if view.layout == crate::manifest::Layout::Lanes && class.sequences.is_none() {
                warnings.push(Issue::new(
                    "view_lanes_no_sequences",
                    format!("view:{}/{}", class.class, view.id),
                    "layout lanes draws the sequences of a document, and the class declares no sequences; the view is drawn for no document",
                ));
            }
            let hub_blocks = view.hubs.iter().flat_map(|h| h.blocks.iter());
            let (collapse_blocks, groups) = match &view.collapse {
                Some(crate::manifest::Collapse::Blocks(c)) => {
                    (c.blocks.as_slice(), c.groups.as_slice())
                }
                _ => (&[][..], &[][..]),
            };
            let group_blocks = groups.iter().map(|g| &g.block);
            let entry_blocks = view.cards.iter().flat_map(|c| c.entries.iter());
            for block in view
                .blocks
                .iter()
                .chain(hub_blocks)
                .chain(collapse_blocks)
                .chain(group_blocks)
                .chain(entry_blocks)
            {
                if let Some(target) = manifest.blocks().aliases.get(block) {
                    warnings.push(Issue::new(
                        "view_alias_block",
                        format!("view:{}/{}", class.class, view.id),
                        format!("{block} is an alias of {target}; name {target}"),
                    ));
                } else if !drawn.contains(block.as_str()) {
                    warnings.push(Issue::new(
                        "view_unknown_block",
                        format!("view:{}/{}", class.class, view.id),
                        format!("the view names the block {block}, which the blocks do not have"),
                    ));
                }
            }
            // A matrix and a cards view drop `hubs` (`view_hubs_matrix`, `view_hubs_cards`): a
            // block in both makes its group there.
            let matrix = view.layout == crate::manifest::Layout::Matrix;
            let cards = view.layout == crate::manifest::Layout::Cards;
            for group in groups.iter().filter(|_| !matrix && !cards) {
                if view
                    .hubs
                    .as_ref()
                    .is_some_and(|h| h.blocks.contains(&group.block))
                {
                    warnings.push(Issue::new(
                        "view_group_hub",
                        format!("view:{}/{}", class.class, view.id),
                        format!(
                            "the block {} is in hubs.blocks and in collapse.groups; its parts stay hubs and make no group",
                            group.block
                        ),
                    ));
                }
            }
            if let (Some(n), crate::manifest::Layout::Nested) = (view.wrap, view.layout) {
                warnings.push(Issue::new(
                    "view_wrap_nested",
                    format!("view:{}/{}", class.class, view.id),
                    format!(
                        "wrap: {n} applies to layout rows; layout nested wraps by width and ignores it"
                    ),
                ));
            }
            if let (Some(n), true) = (view.wrap, matrix) {
                warnings.push(Issue::new(
                    "view_wrap_matrix",
                    format!("view:{}/{}", class.class, view.id),
                    format!(
                        "wrap: {n} applies to layout rows; layout matrix draws no band and ignores it"
                    ),
                ));
            }
            // The view whose bound reaches the focus pages in `sides` does not ignore it (D324).
            let bounds_sides = class
                .sides_bound_view()
                .is_some_and(|v| std::ptr::eq(v, view));
            if let (
                Some(n),
                crate::manifest::Layout::Nested | crate::manifest::Layout::Matrix,
                false,
            ) = (view.wrap_width, view.layout, bounds_sides)
            {
                warnings.push(Issue::new(
                    "view_wrap_width_ignored",
                    format!("view:{}/{}", class.class, view.id),
                    format!(
                        "wrap_width: {n} applies to layouts rows, cards and lanes; layout {} ignores it",
                        view.layout.as_str()
                    ),
                ));
            }
            // `route` decides how layout rows draws its edges; the other layouts ignore it.
            if let Some(route) = view
                .route
                .filter(|_| view.layout != crate::manifest::Layout::Rows)
            {
                warnings.push(Issue::new(
                    "view_route_ignored",
                    format!("view:{}/{}", class.class, view.id),
                    format!(
                        "route: {} applies to layout rows; layout {} ignores it",
                        route.as_str(),
                        view.layout.as_str()
                    ),
                ));
            }
            // `order` names bands of layout rows by their words: a layer name, a family name or
            // a fixed word. The other layouts ignore it.
            if !view.order.is_empty() && view.layout != crate::manifest::Layout::Rows {
                warnings.push(Issue::new(
                    "view_order_ignored",
                    format!("view:{}/{}", class.class, view.id),
                    format!(
                        "order applies to layout rows; layout {} ignores it",
                        view.layout.as_str()
                    ),
                ));
            } else {
                for word in view
                    .order
                    .iter()
                    .filter(|w| !band_words.contains(w.as_str()))
                {
                    warnings.push(Issue::new(
                        "view_unknown_band",
                        format!("view:{}/{}", class.class, view.id),
                        format!(
                            "order names the band {word}, which is no layer name, family name or band word of the pack"
                        ),
                    ));
                }
            }
            if view.hubs.is_some() && matrix {
                warnings.push(Issue::new(
                    "view_hubs_matrix",
                    format!("view:{}/{}", class.class, view.id),
                    "hubs apply to layouts rows and nested; layout matrix draws no badge and ignores them",
                ));
            }
            if view.hubs.is_some() && cards {
                warnings.push(Issue::new(
                    "view_hubs_cards",
                    format!("view:{}/{}", class.class, view.id),
                    "hubs apply to layouts rows and nested; layout cards draws no edge and no badge and ignores them",
                ));
            }
            if view.targets.is_some() && !matrix {
                warnings.push(Issue::new(
                    "view_targets_not_matrix",
                    format!("view:{}/{}", class.class, view.id),
                    format!(
                        "targets apply to layout matrix; layout {} ignores them",
                        view.layout.as_str()
                    ),
                ));
            }
            if view.cells.is_some() && !matrix {
                warnings.push(Issue::new(
                    "view_cells_not_matrix",
                    format!("view:{}/{}", class.class, view.id),
                    format!(
                        "cells apply to layout matrix; layout {} ignores them",
                        view.layout.as_str()
                    ),
                ));
            }
            if view.cards.is_some() && view.layout != crate::manifest::Layout::Cards {
                warnings.push(Issue::new(
                    "view_cards_not_cards",
                    format!("view:{}/{}", class.class, view.id),
                    format!(
                        "cards apply to layout cards; layout {} ignores them",
                        view.layout.as_str()
                    ),
                ));
            }
            if let (Some(collapse), Some(found)) = (&view.collapse, documents.last()) {
                collapse_warnings(&manifest, class, view, collapse, found, &mut warnings);
            }
        }
    }

    // Presentation.
    if let Some(presentation) = &manifest.presentation
        && !presentation.families.is_empty()
    {
        let mut family_of: BTreeMap<&str, &str> = BTreeMap::new();
        for (family, spec) in &presentation.families {
            for block in &spec.blocks {
                if let Some(target) = manifest.blocks().aliases.get(block) {
                    warnings.push(Issue::new(
                        "family_alias_block",
                        format!("family:{family}"),
                        format!("{block} is an alias of {target}; name {target}"),
                    ));
                } else if !drawn.contains(block.as_str()) {
                    warnings.push(Issue::new(
                        "family_unknown_block",
                        format!("family:{family}"),
                        format!("the family names the block {block}, which the blocks do not have"),
                    ));
                }
                if let Some(first) = family_of.insert(block.as_str(), family.as_str()) {
                    warnings.push(Issue::new(
                        "block_in_two_families",
                        format!("block:{block}"),
                        format!("the block is in the families {first} and {family}"),
                    ));
                }
            }
        }
        for block in &blocks {
            if !family_of.contains_key(block.name.as_str()) {
                warnings.push(Issue::new(
                    "block_in_no_family",
                    format!("block:{}", block.name),
                    "the block is in no family; it is drawn in the colour of its layer",
                ));
            }
        }
    }

    // The tool: found or not. Nothing is run.
    let tool = match &manifest.tool {
        None => ToolRow {
            run: None,
            verbs: None,
            state: ToolState::None,
        },
        Some(spec) => {
            let state = match find_program(tool_place.root, &spec.run[0]) {
                Ok(()) => ToolState::Found,
                Err(why) => {
                    warnings.push(tool_place.name(Issue::new(
                        "tool_not_started",
                        format!("tool:{}", spec.run[0]),
                        format!("the tool cannot be started: {why}"),
                    )));
                    ToolState::NotFound
                }
            };
            ToolRow {
                run: Some(spec.run.clone()),
                verbs: Some(spec.verbs.names().into_iter().map(String::from).collect()),
                state,
            }
        }
    };

    if !errors.is_empty() {
        return (Report::refused(errors, warnings), None);
    }

    let mut layers: Vec<LayerRow> = Vec::new();
    for block in &blocks {
        let Some(layer) = &block.layer else { continue };
        match layers.iter_mut().find(|row| row.number == layer.number) {
            Some(row) => row.blocks.push(block.name.clone()),
            None => layers.push(LayerRow {
                number: layer.number,
                name: layer.name.clone(),
                blocks: vec![block.name.clone()],
            }),
        }
    }
    layers.sort_by_key(|row| row.number);
    let class_rows: Vec<ClassRow> = manifest
        .documents
        .iter()
        .zip(&documents)
        .map(|(class, found)| ClassRow {
            class: class.class.clone(),
            shape: class.shape.as_str(),
            documents: found.len(),
        })
        .collect();
    let counts = Counts {
        blocks: blocks.len(),
        layers: layers.len(),
        kpis: kpis.len(),
        planned_blocks: planned.len(),
        document_classes: manifest.documents.len(),
        documents: documents.iter().map(Vec::len).sum(),
        broken_documents: manifest
            .documents
            .iter()
            .zip(&documents)
            .filter(|(class, _)| class.expect == Some(Expect::Invalid))
            .map(|(_, found)| found.len())
            .sum(),
    };
    let report = Report {
        format: FORMAT,
        valid: true,
        pack: Some(manifest.pack.clone()),
        title: Some(manifest.title.clone()),
        visibility: Some(match manifest.visibility {
            Visibility::Public => "public",
            Visibility::Private => "private",
        }),
        extends: manifest.extends.clone(),
        level: Some(manifest.level()),
        counts: Some(counts),
        layers: Some(layers),
        documents: Some(class_rows),
        tool: Some(tool),
        errors,
        warnings,
    };
    let pack = Pack {
        root,
        base,
        manifest,
        model,
        blocks,
        contracts,
        kpis,
        documents,
    };
    (report, Some(pack))
}

/// The contract blocks of `blocks.contracts`, read in `root`: one per stem of a `.yaml` or
/// `.yml` file at any depth under its directory and one per such file a glob of `also` matches
/// (its stem without `strip`), by name, without the names of blocks of `blocks`. Only the file
/// names are read. A path that is no directory of the pack, a match outside the pack, and a name
/// that is the domain of a block under another name, are errors.
fn read_contracts(
    root: &Path,
    spec: &manifest::Contracts,
    blocks: &[Block],
) -> Result<Vec<Block>, Issue> {
    let dir = resolve(root, &spec.path)?;
    if !dir.is_dir() {
        return Err(Issue::new(
            "contracts_missing",
            format!("path:{}", spec.path),
            "blocks.contracts.path is no directory",
        ));
    }
    let mut stems = BTreeSet::new();
    contract_stems(&dir, &mut stems);
    for pattern in &spec.also {
        beside_stems(root, pattern, spec.strip.as_deref(), &mut stems)?;
    }
    // A stem that is the domain of a block under another name would be a second block named
    // like that domain: refused, as an alias whose key is a domain is.
    for stem in &stems {
        if let Some(block) = blocks.iter().find(|b| b.domain == *stem && b.name != *stem) {
            return Err(Issue::new(
                "manifest_invalid",
                format!("contract:{stem}"),
                format!(
                    "blocks.contracts holds the contract {stem}, which is the domain of the block {}; a contract is no block of blocks.path",
                    block.name
                ),
            ));
        }
    }
    let layer = spec.layer.as_ref().map(|l| Layer {
        number: l.number,
        name: l.name.clone(),
    });
    Ok(stems
        .into_iter()
        .filter(|stem| !blocks.iter().any(|b| b.name == *stem))
        .map(|name| Block {
            domain: name.clone(),
            name,
            layer: layer.clone(),
        })
        .collect())
}

/// The stems of the YAML files under `dir`, at any depth; a symbolic link to a directory is not
/// followed, and a name that starts with a dot is passed over.
fn contract_stems(dir: &Path, stems: &mut BTreeSet<String>) {
    for entry in std::fs::read_dir(dir).into_iter().flatten().flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        if name.starts_with('.') {
            continue;
        }
        if entry.file_type().is_ok_and(|t| t.is_dir()) {
            contract_stems(&entry.path(), stems);
        } else if let Some(stem) = yaml_stem(&name) {
            stems.insert(stem.to_string());
        }
    }
}

/// The stem of a `.yaml` or `.yml` file name; none for another name or an empty stem.
fn yaml_stem(name: &str) -> Option<&str> {
    name.strip_suffix(".yaml")
        .or_else(|| name.strip_suffix(".yml"))
        .filter(|stem| !stem.is_empty())
}

/// The names of the contract files the glob `pattern` of `blocks.contracts.also` matches in
/// `root`: per `.yaml` or `.yml` file its stem, without `strip` when the stem ends with it and
/// more is left. `*` does not cross a slash and matches no name that starts with a dot. A file
/// that resolves outside the pack is an error.
fn beside_stems(
    root: &Path,
    pattern: &str,
    strip: Option<&str>,
    stems: &mut BTreeSet<String>,
) -> Result<(), Issue> {
    let full = format!(
        "{}/{pattern}",
        glob::Pattern::escape(&root.to_string_lossy())
    );
    let options = glob::MatchOptions {
        require_literal_separator: true,
        require_literal_leading_dot: true,
        ..glob::MatchOptions::new()
    };
    let matches = glob::glob_with(&full, options).map_err(|error| {
        Issue::new(
            "path_invalid",
            format!("path:{pattern}"),
            format!("is no glob: {error}"),
        )
    })?;
    for path in matches.flatten() {
        let name = path
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        let Some(stem) = yaml_stem(&name) else {
            continue;
        };
        if !path.is_file() {
            continue;
        }
        resolved_inside(root, &path)
            .map_err(|why| Issue::new("path_leaves_pack", format!("path:{pattern}"), why))?;
        let stem = strip
            .and_then(|s| stem.strip_suffix(s))
            .filter(|s| !s.is_empty())
            .unwrap_or(stem);
        stems.insert(stem.to_string());
    }
    Ok(())
}

/// Resolves a relative path of the manifest that must exist inside the pack.
fn resolve(root: &Path, text: &str) -> Result<PathBuf, Issue> {
    resolved_inside(root, &root.join(text)).map_err(|why| {
        let code = if root.join(text).exists() {
            "path_leaves_pack"
        } else {
            "path_missing"
        };
        Issue::new(code, format!("path:{text}"), why)
    })
}

/// Reads a YAML file named by a relative path of the manifest.
fn read_yaml(root: &Path, text: &str) -> Result<Value, Issue> {
    let path = resolve(root, text)?;
    let content = std::fs::read_to_string(&path).map_err(|error| {
        Issue::new(
            "path_unreadable",
            format!("path:{text}"),
            format!("cannot be read: {error}"),
        )
    })?;
    serde_yaml_ng::from_str(&content).map_err(|error| {
        Issue::new(
            "path_unreadable",
            format!("path:{text}"),
            format!("is no YAML document: {error}"),
        )
    })
}

/// The blocks of the compiled model, each with the layer of the directory its file is in.
fn read_blocks(
    root: &Path,
    blocks_dir: &Path,
    spec: &manifest::Blocks,
    model: &Value,
    warnings: &mut Vec<Issue>,
) -> Result<Vec<Block>, Issue> {
    let subject = format!("path:{}", spec.path);
    let Some(domains) = model.get("domains").and_then(Value::as_object) else {
        return Err(Issue::new(
            "blocks_refused",
            subject,
            "the compiled model has no domains",
        ));
    };

    // domain -> layer, from the specification list of ess-inputs.yaml
    let inputs = blocks_dir.join("ess-inputs.yaml");
    let inputs: Value = std::fs::read_to_string(&inputs)
        .ok()
        .and_then(|text| serde_yaml_ng::from_str(&text).ok())
        .unwrap_or(Value::Null);
    let mut order: Vec<(String, Option<Layer>)> = Vec::new();
    for entry in inputs
        .get("specification")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
    {
        if relative_inside(entry).is_err() {
            continue;
        }
        let Ok(file) = resolved_inside(root, &blocks_dir.join(entry)) else {
            continue;
        };
        let domain = std::fs::read_to_string(&file)
            .ok()
            .and_then(|text| serde_yaml_ng::from_str::<Value>(&text).ok())
            .and_then(|value| {
                value
                    .get("domain")
                    .and_then(Value::as_str)
                    .map(String::from)
            });
        let Some(domain) = domain else { continue };
        let parts: Vec<&str> = entry.split('/').collect();
        let layer = if parts.len() == 2 {
            layer_of(parts[0])
        } else {
            None
        };
        order.push((domain, layer));
    }
    for domain in domains.keys() {
        if !order.iter().any(|(d, _)| d == domain) {
            order.push((domain.clone(), None));
        }
    }

    let mut blocks = Vec::new();
    for (domain, layer) in order {
        if !domains.contains_key(&domain) {
            continue;
        }
        let name = match &spec.strip_prefix {
            Some(prefix) => match domain.strip_prefix(prefix.as_str()) {
                Some(rest) => rest.to_string(),
                None => {
                    warnings.push(Issue::new(
                        "block_prefix",
                        format!("block:{domain}"),
                        format!("the domain does not start with {prefix}, which blocks.strip_prefix names"),
                    ));
                    domain.clone()
                }
            },
            None => domain.clone(),
        };
        if layer.is_none() {
            warnings.push(Issue::new(
                "block_without_layer",
                format!("block:{name}"),
                "the file of the block is in no numbered layer directory directly under blocks.path",
            ));
        }
        blocks.push(Block {
            name,
            domain,
            layer,
        });
    }
    Ok(blocks)
}

/// The layer a directory name `<number>-<name>` stands for.
fn layer_of(dir: &str) -> Option<Layer> {
    let (number, name) = dir.split_once('-')?;
    if number.is_empty() || !number.bytes().all(|b| b.is_ascii_digit()) || name.is_empty() {
        return None;
    }
    Some(Layer {
        number: number.parse().ok()?,
        name: name.to_string(),
    })
}

/// The warnings of a class's `sequences` over its documents, read as their pages read them:
///
/// - `sequence_empty`: no document of the class holds the key `at` (a class without a readable
///   document is `class_empty` or `document_unreadable` already).
/// - `sequence_unknown_step`: a step of a sequence that resolves to no link of its document,
///   none or several matching it ([`crate::graph::Graph::steps_of`]), one per step; it is drawn
///   as a `?` edge to a dashed box.
fn sequence_warnings(
    manifest: &Manifest,
    class: &DocumentClass,
    spec: &manifest::Sequences,
    documents: &[Document],
    warnings: &mut Vec<Issue>,
) {
    let read: Vec<(&str, &Value)> = documents
        .iter()
        .filter_map(|d| Some((d.path.as_str(), d.value.as_ref()?)))
        .collect();
    if !read.is_empty() && !read.iter().any(|(_, v)| v.get(&spec.at).is_some()) {
        warnings.push(Issue::new(
            "sequence_empty",
            format!("class:{}", class.class),
            format!(
                "no document of the class holds the key {}, which sequences.at names",
                spec.at
            ),
        ));
    }
    for (path, value) in read {
        if value.get(&spec.at).is_none() {
            continue;
        }
        let graph = crate::graph::read_with_aliases(
            class,
            path,
            value,
            &manifest.blocks().fields(),
            &manifest.blocks().aliases,
        );
        for sequence in &graph.sequences {
            for (step, link) in sequence.steps.iter().zip(graph.steps_of(sequence)) {
                if link.is_none() {
                    warnings.push(Issue::new(
                        "sequence_unknown_step",
                        format!("document:{path}"),
                        format!(
                            "the step {step} of the sequence {} names no link of the document, or several",
                            sequence.name
                        ),
                    ));
                }
            }
        }
    }
}

/// The warnings of a view's `collapse` over the documents of its class, read as their pages read
/// them (with the manifest's aliases). A region is a part of the view's blocks that its `where`
/// selects and that such a part sits `in`.
///
/// - `view_unknown_collapse`: an id `collapse` lists that is a region of no document: no part
///   has it, or parts are only `per` it. When it is a region of the view's blocks that `where`
///   takes away, the message says that the view's `where` leaves it (or every part inside it)
///   out.
/// - `view_region_edges`: a region named [`manifest::REGION_EDGES`] that the view would collapse;
///   it stays expanded, since its view would take the id of the view `<id>/edges`. The same for
///   a group of the block [`manifest::REGION_EDGES`] without `by` that two parts or more of a
///   document would make: they stay plain parts.
/// - `view_unknown_group_field`: a group's `by` that no part of its block has in a document: no
///   part resolves the path ([`manifest::group_by_value`]).
fn collapse_warnings(
    manifest: &Manifest,
    class: &DocumentClass,
    view: &manifest::View,
    collapse: &manifest::Collapse,
    documents: &[Document],
    warnings: &mut Vec<Issue>,
) {
    use manifest::Collapse;
    let subject = format!("view:{}/{}", class.class, view.id);
    let mut regions: BTreeSet<String> = BTreeSet::new();
    let mut left_out: BTreeSet<String> = BTreeSet::new();
    let mut emptied: BTreeSet<String> = BTreeSet::new();
    let mut edges_in: Vec<&str> = Vec::new();
    let groups = match collapse {
        Collapse::Blocks(c) => c.groups.as_slice(),
        _ => &[],
    };
    let mut with_field: BTreeSet<(&str, &str)> = BTreeSet::new();
    let mut grouped_edges_in: Vec<&str> = Vec::new();
    let mut one_region_in: Vec<&str> = Vec::new();
    for document in documents {
        let Some(value) = &document.value else {
            continue;
        };
        let graph = crate::graph::read_with_aliases(
            class,
            &document.path,
            value,
            &manifest.blocks().fields(),
            &manifest.blocks().aliases,
        );
        let of_blocks: BTreeMap<&str, &crate::graph::Part> = graph
            .parts
            .iter()
            .filter(|p| {
                view.blocks.is_empty() || p.block.as_ref().is_some_and(|b| view.blocks.contains(b))
            })
            .map(|p| (p.id.as_str(), p))
            .collect();
        let shown: BTreeMap<&str, &crate::graph::Part> = of_blocks
            .iter()
            .filter(|(_, p)| manifest::where_selects(&view.r#where, &p.fields))
            .map(|(id, p)| (*id, *p))
            .collect();
        let held_in = |parts: &BTreeMap<&str, &crate::graph::Part>| -> BTreeSet<String> {
            parts
                .values()
                .filter_map(|p| p.inside.as_deref().filter(|h| *h != p.id))
                .filter(|h| parts.contains_key(h))
                .map(String::from)
                .collect()
        };
        let held_set = held_in(&shown);
        let held: BTreeSet<&str> = held_set.iter().map(String::as_str).collect();
        // A region of the view's blocks that `where` takes away: the part itself, or every part
        // inside it, is left out.
        for h in held_in(&of_blocks).difference(&held_set) {
            if shown.contains_key(h.as_str()) {
                emptied.insert(h.clone());
            } else {
                left_out.insert(h.clone());
            }
        }
        regions.extend(held.iter().map(|h| h.to_string()));
        // The layout's rule: `all` passes through a root and takes the regions in no region but
        // the roots.
        let parents: BTreeMap<&str, &str> = shown
            .values()
            .filter_map(|p| {
                let h = p.inside.as_deref()?;
                (h != p.id && shown.contains_key(h)).then_some((p.id.as_str(), h))
            })
            .collect();
        let keys: Vec<&str> = shown.keys().copied().collect();
        let roots = match collapse {
            Collapse::Every(_) => crate::graph::collapse_roots(&parents, &keys),
            _ => Vec::new(),
        };
        // A view of layout lanes ignores `collapse` (`ViewSpec::from` in metaspec-layout drops
        // it, and for no other layout): it draws no region box (D298).
        if view.layout != manifest::Layout::Lanes
            && shown.len() >= 2
            && largest_region(&shown, &parents, &roots, collapse) * 10 > shown.len() * 9
        {
            one_region_in.push(document.path.as_str());
        }
        if let Some(part) = shown.get(manifest::REGION_EDGES)
            && held.contains(manifest::REGION_EDGES)
        {
            let collapsed = match collapse {
                Collapse::Every(_) => {
                    !roots.contains(&manifest::REGION_EDGES)
                        && crate::graph::in_ancestors(&parents, manifest::REGION_EDGES)
                            .iter()
                            .all(|a| roots.contains(a))
                }
                Collapse::Parts(ids) => ids.iter().any(|id| id == manifest::REGION_EDGES),
                Collapse::Blocks(c) => part.block.as_ref().is_some_and(|b| c.blocks.contains(b)),
            };
            if collapsed {
                edges_in.push(document.path.as_str());
            }
        }
        for group in groups {
            // An alias word is `view_alias_block`; its field is the field of the block it names.
            let block = manifest
                .blocks()
                .aliases
                .get(&group.block)
                .unwrap_or(&group.block);
            if let Some(by) = &group.by
                && graph.parts.iter().any(|p| {
                    p.block.as_ref() == Some(block)
                        && manifest::group_by_value(&p.fields, by).is_some()
                })
            {
                with_field.insert((group.block.as_str(), by.as_str()));
            }
        }
        // A group of the block `edges` without `by`: its box id would be `edges`.
        if groups
            .iter()
            .any(|g| g.block == manifest::REGION_EDGES && g.by.is_none())
        {
            // A matrix and a cards view drop `hubs`: their hub parts are members of the group.
            let hubs = view
                .hubs
                .clone()
                .filter(|_| {
                    !matches!(
                        view.layout,
                        manifest::Layout::Matrix | manifest::Layout::Cards
                    )
                })
                .unwrap_or_default();
            let shown_other =
                |id: Option<&str>, own: &str| id.is_some_and(|h| h != own && shown.contains_key(h));
            let members = shown
                .values()
                .filter(|p| p.block.as_deref() == Some(manifest::REGION_EDGES))
                .filter(|p| {
                    !shown_other(p.inside.as_deref(), &p.id)
                        && !held.contains(p.id.as_str())
                        && !shown_other(p.per.as_deref(), &p.id)
                        && !hubs.parts.contains(&p.id)
                        && !hubs.blocks.iter().any(|b| b == manifest::REGION_EDGES)
                })
                .count();
            if members >= 2 {
                grouped_edges_in.push(document.path.as_str());
            }
        }
    }
    // A class without a document is `class_empty` already; it names no field.
    let read = documents.iter().any(|d| d.value.is_some());
    for group in groups.iter().filter(|_| read) {
        if let Some(by) = &group.by
            && !with_field.contains(&(group.block.as_str(), by.as_str()))
        {
            warnings.push(Issue::new(
                "view_unknown_group_field",
                &subject,
                format!(
                    "the view groups the block {} by {by}, which no part of the block has in a document of the class",
                    group.block
                ),
            ));
        }
    }
    if !grouped_edges_in.is_empty() {
        warnings.push(Issue::new(
            "view_region_edges",
            &subject,
            format!(
                "the view would group the parts of the block {} of {} as one box {}; they stay plain parts, since its view would take the id {}/{}",
                manifest::REGION_EDGES,
                grouped_edges_in.join(", "),
                manifest::REGION_EDGES,
                view.id,
                manifest::REGION_EDGES
            ),
        ));
    }
    if let Collapse::Parts(ids) = collapse {
        for id in ids {
            if regions.contains(id) {
                continue;
            }
            let message = if left_out.contains(id) {
                format!(
                    "the view collapses {id}, a region (a part other parts sit in) of a document of the class; {id} is left out by the view's where"
                )
            } else if emptied.contains(id) {
                format!(
                    "the view collapses {id}, a region (a part other parts sit in) of a document of the class; the parts inside {id} are left out by the view's where"
                )
            } else {
                format!(
                    "the view collapses {id}, which is a region (a part other parts sit in) of no document of the class"
                )
            };
            warnings.push(Issue::new("view_unknown_collapse", &subject, message));
        }
    }
    if !edges_in.is_empty() {
        warnings.push(Issue::new(
            "view_region_edges",
            &subject,
            format!(
                "the view would collapse the region {} of {}; it stays expanded, since its view would take the id {}/{}",
                manifest::REGION_EDGES,
                edges_in.join(", "),
                view.id,
                manifest::REGION_EDGES
            ),
        ));
    }
    if !one_region_in.is_empty() {
        warnings.push(Issue::new(
            "view_collapse_one_region",
            &subject,
            format!(
                "one collapsed region (the region and the parts inside it) holds more than 90 % of the shown parts of {}; the view draws each of them as about one box",
                one_region_in.join(", ")
            ),
        ));
    }
}

/// The parts of the largest region `collapse` collapses among `shown`, the region counted: the
/// layout's rule (`metaspec-layout`, `regions`). A region is a shown part a shown part sits `in`
/// (`parents`: each shown part that sits `in` another, to that one; a chain of `in` is cut where
/// it closes); `all` takes the regions in no region but the `roots`
/// ([`crate::graph::collapse_roots`]), a list of ids the regions it names, `blocks` the regions
/// of its blocks; a region inside a collapsed region is inside its box, and a region named
/// [`manifest::REGION_EDGES`] is not collapsed. 0 when the view collapses no region.
fn largest_region<'a>(
    shown: &BTreeMap<&'a str, &crate::graph::Part>,
    parents: &BTreeMap<&'a str, &'a str>,
    roots: &[&'a str],
    collapse: &manifest::Collapse,
) -> usize {
    use manifest::Collapse;
    let ancestors = |id: &'a str| crate::graph::in_ancestors(parents, id);
    let holders: BTreeSet<&str> = parents.values().copied().collect();
    let named: BTreeSet<&str> = holders
        .into_iter()
        .filter(|&r| {
            r != manifest::REGION_EDGES
                && match collapse {
                    Collapse::Every(_) => {
                        !roots.contains(&r) && ancestors(r).iter().all(|a| roots.contains(a))
                    }
                    Collapse::Parts(ids) => ids.iter().any(|id| id == r),
                    Collapse::Blocks(c) => shown[r]
                        .block
                        .as_ref()
                        .is_some_and(|b| c.blocks.contains(b)),
                }
        })
        .collect();
    let outer: Vec<&str> = named
        .iter()
        .copied()
        .filter(|&r| !ancestors(r).iter().any(|a| named.contains(a)))
        .collect();
    let mut size: BTreeMap<&str, usize> = outer.iter().map(|&r| (r, 1)).collect();
    for &id in shown.keys() {
        if let Some(r) = ancestors(id).into_iter().find(|a| size.contains_key(a)) {
            *size.get_mut(r).expect("an outer region") += 1;
        }
    }
    size.into_values().max().unwrap_or(0)
}

fn read_class(
    root: &Path,
    class: &DocumentClass,
    warnings: &mut Vec<Issue>,
) -> Result<Vec<Document>, Issue> {
    let base = glob::Pattern::escape(&root.to_string_lossy());
    // An exclude is matched against the path in the pack as `shown` writes it, which has no `.`
    // component and no empty one: `./d/*.yaml` names what `d/*.yaml` names.
    let exclude = class
        .exclude
        .iter()
        .map(|pattern| {
            let whole = pattern
                .split('/')
                .filter(|part| !part.is_empty() && *part != ".")
                .collect::<Vec<_>>()
                .join("/");
            glob::Pattern::new(&whole).map_err(|error| {
                Issue::new(
                    "path_invalid",
                    format!("path:{pattern}"),
                    format!("is no glob: {error}"),
                )
            })
        })
        .collect::<Result<Vec<_>, _>>()?;
    let whole_names = glob::MatchOptions {
        require_literal_separator: true,
        ..glob::MatchOptions::new()
    };
    let mut files = BTreeSet::new();
    let mut left_out = vec![0usize; exclude.len()];
    for pattern in &class.paths {
        let full = format!("{base}/{pattern}");
        let matches = glob::glob(&full).map_err(|error| {
            Issue::new(
                "path_invalid",
                format!("path:{pattern}"),
                format!("is no glob: {error}"),
            )
        })?;
        for path in matches.flatten() {
            if !path.is_file() {
                continue;
            }
            let rel = shown(root, &path);
            let hits: Vec<usize> = (0..exclude.len())
                .filter(|&i| exclude[i].matches_with(&rel, whole_names))
                .collect();
            if !hits.is_empty() {
                for i in hits {
                    left_out[i] += 1;
                }
                continue;
            }
            resolved_inside(root, &path)
                .map_err(|why| Issue::new("path_leaves_pack", format!("path:{pattern}"), why))?;
            files.insert(path);
        }
    }
    for (glob, count) in class.exclude.iter().zip(&left_out) {
        if *count == 0 {
            warnings.push(Issue::new(
                "exclude_matches_nothing",
                format!("path:{glob}"),
                format!(
                    "the exclude of the class {} matches no file its paths match",
                    class.class
                ),
            ));
        }
    }
    let matched = files.len();
    let read: Vec<(PathBuf, Option<Value>, Option<String>)> = files
        .into_iter()
        .map(|path| {
            let bytes = std::fs::read(&path).ok();
            let value = bytes
                .as_deref()
                .and_then(|b| std::str::from_utf8(b).ok())
                .and_then(|text| serde_yaml_ng::from_str::<Value>(text).ok());
            let digest = bytes.as_deref().map(crate::search::result::digest);
            (path, value, digest)
        })
        .filter(|(_, value, _)| of_formats(class, value.as_ref()))
        .collect();
    if read.is_empty() {
        let message = if matched > 0 {
            "the formats of the class leave out every file its paths match"
        } else if left_out.iter().any(|n| *n > 0) {
            "the exclude of the class leaves out every file its paths match"
        } else {
            "the paths of the class match no file"
        };
        warnings.push(Issue::new(
            "class_empty",
            format!("class:{}", class.class),
            message,
        ));
    }
    let mut documents = Vec::new();
    for (path, value, digest) in read {
        let rel = shown(root, &path);
        match &value {
            None => warnings.push(Issue::new(
                "document_unreadable",
                format!("document:{rel}"),
                "the document is no YAML document",
            )),
            Some(doc) if doc.get(&class.name).and_then(Value::as_str).is_none() => {
                warnings.push(Issue::new(
                    "document_without_name",
                    format!("document:{rel}"),
                    format!(
                        "the document has no `{}`, which the class names as its name",
                        class.name
                    ),
                ))
            }
            Some(_) => {}
        }
        if class.shape == Shape::PartsLinks
            && let Some(doc) = &value
            && doc.get("parts").is_some_and(|p| !p.is_object())
        {
            warnings.push(Issue::new(
                "document_parts",
                format!("document:{rel}"),
                "`parts` is no mapping from a name to a part",
            ));
        }
        documents.push(Document {
            path: rel,
            value,
            digest,
        });
    }
    Ok(documents)
}

/// Whether a file `paths` match belongs to the class by its `format` (D285): always without
/// `formats`; else when its top-level `format` is one of them or it has no `format` (the
/// retired form, a file that is no YAML mapping, and a `format` that is no text, D301).
fn of_formats(class: &DocumentClass, value: Option<&Value>) -> bool {
    if class.formats.is_empty() {
        return true;
    }
    match value.and_then(|v| v.get("format")).and_then(Value::as_str) {
        None => true,
        Some(format) => class.formats.iter().any(|w| w == format),
    }
}

/// Whether the first element of `tool.run` names a program that can be started: a path inside
/// the pack (it has a slash) to an executable file, or a name found on PATH.
fn find_program(root: &Path, program: &str) -> Result<(), String> {
    if program.contains('/') {
        let path = resolved_inside(root, &root.join(program))
            .map_err(|_| format!("{program} is no file inside the pack"))?;
        return if executable(&path) {
            Ok(())
        } else {
            Err(format!("{program} {NOT_EXECUTABLE}"))
        };
    }
    let path = std::env::var_os("PATH").unwrap_or_default();
    if std::env::split_paths(&path).any(|dir| executable(&dir.join(program))) {
        Ok(())
    } else {
        Err(format!("{program} is not on PATH"))
    }
}

/// Why a path inside the pack is no program.
#[cfg(unix)]
const NOT_EXECUTABLE: &str = "is not executable";
#[cfg(windows)]
const NOT_EXECUTABLE: &str = "is no program Windows starts (.exe, .com, .bat or .cmd)";

/// A file with an execute bit.
#[cfg(unix)]
fn executable(path: &Path) -> bool {
    use std::os::unix::fs::PermissionsExt;
    std::fs::metadata(path).is_ok_and(|m| m.is_file() && m.permissions().mode() & 0o111 != 0)
}

/// A file Windows starts by that path: the file of [`crate::paths::windows_program`] for its file
/// name, as `std::process::Command` starts it. A script for a Unix shell (`.sh`) is no program
/// here.
#[cfg(windows)]
fn executable(path: &Path) -> bool {
    let Some(name) = path.file_name().and_then(|n| n.to_str()) else {
        return false;
    };
    let file = path.with_file_name(crate::paths::windows_program(name));
    std::fs::metadata(file).is_ok_and(|m| m.is_file())
}
