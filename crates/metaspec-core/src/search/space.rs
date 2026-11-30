//! The candidate space of one `parts-links/1` document: the places its author marked
//! (`{value, vary}`, read by [`crate::graph`]), the values each may take, and the candidates
//! they make. A candidate changes only marked places, each by a `set_field` edit
//! (`decision-blocker:search-edits`, answer A).
//!
//! The places are in document order: parts, then links, then the document's own keys. Point 0
//! is every place at its original value; points 1 upward are the other combinations in odometer
//! order, the last place changing fastest, the original combination left out.

use crate::graph::{self, Found};
use crate::manifest::DocumentClass;
use crate::search::result::{Edit, PATCH_FORMAT, Patch};
use serde::Serialize;
use serde_json::Value;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

/// A marked place and the values it may take.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Place {
    /// `part:<name>`, `link:<id>` or `document`.
    pub subject: String,
    /// The place below its subject, as the graph's markers write it.
    pub path: String,
    /// The original value.
    pub value: Value,
    /// The values of `vary`, the original value among them ([`graph::range`]).
    pub range: Vec<Value>,
    /// The JSON pointer of the `{value, vary}` mapping in the document.
    #[serde(skip)]
    pointer: String,
    /// The position of the original value in `range`.
    #[serde(skip)]
    original: usize,
}

/// A mapping of exactly `value` and `vary` that is no place: its `vary` is in neither form, it
/// is a link's `from`, `to` or `carries` or inside one, it is inside a mark's `value` or `vary`
/// (D432), it is no field a search varies (a part, a link or the document itself, or under a
/// `parts` or `links` the graph does not read), or its subject and path are those of an earlier
/// place (a key with `.` writes the same path as a nested key).
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Ignored {
    pub subject: String,
    pub path: String,
    /// Why it is no place; `path already taken` for a second place at the same path.
    pub reason: String,
}

/// The marked places of one document and the places passed over.
#[derive(Debug, Clone, PartialEq)]
pub struct Space {
    pub places: Vec<Place>,
    pub ignored: Vec<Ignored>,
    document: Value,
}

/// One candidate: the document with each place set to the value of a point, `vary` kept, and
/// the edits from the original document.
#[derive(Debug, Clone, PartialEq)]
pub struct Candidate {
    pub document: Value,
    /// One `set_field` per place whose value differs from the original, in place order.
    pub edits: Patch,
}

/// A candidate written as a file; the file and its directory are removed when this is dropped.
#[derive(Debug)]
pub struct Written {
    dir: PathBuf,
    path: PathBuf,
}

impl Written {
    /// The written file.
    pub fn path(&self) -> &Path {
        &self.path
    }
}

impl Drop for Written {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

impl Space {
    /// The space of the document `doc` of `class` at `path`, read as
    /// [`graph::read_with_aliases`] reads it.
    pub fn read(
        class: &DocumentClass,
        path: &str,
        doc: &Value,
        block_fields: &[String],
        aliases: &BTreeMap<String, String>,
    ) -> Space {
        let (_, found) = graph::read_found(class, path, doc, block_fields, aliases);
        let mut places = Vec::new();
        let mut ignored = Vec::new();
        for Found {
            subject,
            path,
            pointer,
            marker,
        } in found
        {
            let taken = places
                .iter()
                .any(|p: &Place| p.subject == subject && p.path == path);
            match marker {
                Ok(_) if taken => ignored.push(Ignored {
                    subject,
                    path,
                    reason: String::from("path already taken"),
                }),
                Ok(m) => {
                    let range = graph::range(&m.value, &m.vary).expect("a marker has a range");
                    let original = range
                        .iter()
                        .position(|v| graph::same(v, &m.value))
                        .expect("the range holds the original value");
                    places.push(Place {
                        subject,
                        path,
                        value: m.value,
                        range,
                        pointer,
                        original,
                    });
                }
                Err(reason) => ignored.push(Ignored {
                    subject,
                    path,
                    reason,
                }),
            }
        }
        Space {
            places,
            ignored,
            document: doc.clone(),
        }
    }

    /// The number of points: the product of the range lengths, saturating; 1 without places.
    pub fn size(&self) -> u64 {
        self.places
            .iter()
            .fold(1u64, |n, p| n.saturating_mul(p.range.len() as u64))
    }

    /// Whether the points pass what a u64 numbers ([`Space::size`] saturates): `search::run`
    /// refuses such a document, and the quality measure passes its places over (D433).
    pub fn too_large(&self) -> bool {
        self.size() == u64::MAX
    }

    /// The point whose positions in each range are `at`, one per place, the inverse of
    /// [`Space::positions`]; none when a position is past its range or the number passes u64.
    pub(crate) fn number(&self, at: &[usize]) -> Option<u64> {
        if at.len() != self.places.len()
            || self.places.iter().zip(at).any(|(p, &i)| i >= p.range.len())
        {
            return None;
        }
        if self.places.iter().zip(at).all(|(p, &i)| i == p.original) {
            return Some(0);
        }
        let odometer = |pick: &dyn Fn(&Place, usize) -> usize| {
            self.places.iter().zip(at).fold(0u128, |r, (p, &i)| {
                r.saturating_mul(p.range.len() as u128)
                    .saturating_add(pick(p, i) as u128)
            })
        };
        let rank = odometer(&|p, _| p.original);
        let c = odometer(&|_, i| i);
        u64::try_from(if c < rank { c + 1 } else { c }).ok()
    }

    /// The positions in each range of point `n`; none past the last point.
    pub(crate) fn positions(&self, n: u64) -> Option<Vec<usize>> {
        if n == 0 {
            return Some(self.places.iter().map(|p| p.original).collect());
        }
        // The rank of the original combination in odometer order, saturating.
        let rank = self.places.iter().fold(0u128, |r, p| {
            r.saturating_mul(p.range.len() as u128)
                .saturating_add(p.original as u128)
        });
        let j = u128::from(n - 1);
        let mut c = if j < rank { j } else { j + 1 };
        let mut at = vec![0; self.places.len()];
        for (i, p) in self.places.iter().enumerate().rev() {
            let len = p.range.len() as u128;
            at[i] = (c % len) as usize;
            c /= len;
        }
        (c == 0).then_some(at)
    }

    /// The value of each place at point `n`, in place order; none past the last point.
    pub fn point(&self, n: u64) -> Option<Vec<Value>> {
        let at = self.positions(n)?;
        Some(
            self.places
                .iter()
                .zip(at)
                .map(|(p, i)| self.value_at(p, i))
                .collect(),
        )
    }

    fn value_at(&self, place: &Place, i: usize) -> Value {
        if i == place.original {
            place.value.clone()
        } else {
            place.range[i].clone()
        }
    }

    /// The candidate of point `n`; none past the last point.
    pub fn candidate(&self, n: u64) -> Option<Candidate> {
        let at = self.positions(n)?;
        let mut document = self.document.clone();
        let mut edits = Vec::new();
        for (place, i) in self.places.iter().zip(at) {
            if i == place.original {
                continue;
            }
            let value = self.value_at(place, i);
            if let Some(slot) = document.pointer_mut(&format!("{}/value", place.pointer)) {
                *slot = value.clone();
            }
            edits.push(Edit::SetField {
                subject: place.subject.clone(),
                path: place.path.clone(),
                value,
            });
        }
        Some(Candidate {
            document,
            edits: Patch {
                format: PATCH_FORMAT.to_string(),
                edits,
            },
        })
    }
}

impl Candidate {
    /// Writes the document as YAML into a new directory under `<state>/search/` (`state` is
    /// metaspec's state directory, [`crate::tool::state_dir`]), under the file name of
    /// `original`, the path of the original document. Comments of the original are not kept.
    pub fn write(&self, state: &Path, original: &str) -> std::io::Result<Written> {
        self.write_beside(state, original, None)
    }

    /// Writes the document as [`Candidate::write`] does and, with `root` (the pack directory
    /// `original` is relative to), copies beside it the companions of the original: every
    /// regular file in the original's directory whose name is the original's stem followed by a
    /// dot (`journeys.binding.yaml` beside `journeys.yaml`), the original itself excepted. A
    /// tool that reads a file beside a document then reads it beside the candidate too.
    pub fn write_beside(
        &self,
        state: &Path,
        original: &str,
        root: Option<&Path>,
    ) -> std::io::Result<Written> {
        let written = self.write_alone(state, original)?;
        if let Some(root) = root {
            copy_companions(&root.join(original), &written.dir)?;
        }
        Ok(written)
    }

    fn write_alone(&self, state: &Path, original: &str) -> std::io::Result<Written> {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let name = Path::new(original)
            .file_name()
            .ok_or_else(|| std::io::Error::other(format!("{original} names no file")))?;
        let base = state.join("search");
        std::fs::create_dir_all(&base)?;
        let dir = loop {
            let n = NEXT.fetch_add(1, Ordering::Relaxed);
            let dir = base.join(format!("{}-{n}", std::process::id()));
            match std::fs::create_dir(&dir) {
                Ok(()) => break dir,
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
                Err(e) => return Err(e),
            }
        };
        let written = Written {
            path: dir.join(name),
            dir,
        };
        let text = serde_yaml_ng::to_string(&self.document).map_err(std::io::Error::other)?;
        std::fs::write(&written.path, text)?;
        Ok(written)
    }
}

/// Copies into `dir` every regular file beside `source` whose name is the stem of `source`
/// followed by a dot, `source` itself excepted; a link is not followed. No directory beside
/// `source`, or no stem, copies nothing.
fn copy_companions(source: &Path, dir: &Path) -> std::io::Result<()> {
    let (Some(parent), Some(stem), Some(own)) =
        (source.parent(), source.file_stem(), source.file_name())
    else {
        return Ok(());
    };
    let prefix = format!("{}.", stem.to_string_lossy());
    let Ok(entries) = std::fs::read_dir(parent) else {
        return Ok(());
    };
    for entry in entries.flatten() {
        let name = entry.file_name();
        if name == own || !name.to_string_lossy().starts_with(&prefix) {
            continue;
        }
        if entry.file_type().is_ok_and(|t| t.is_file()) {
            std::fs::copy(entry.path(), dir.join(&name))?;
        }
    }
    Ok(())
}
