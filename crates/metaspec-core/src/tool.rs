//! The pack's tool: trust, and one run of a verb under a deadline (see "The tool adapter" in
//! `design/metaspec.md`).
//!
//! metaspec runs a pack's tool only for a pack the user trusted: `metaspec trust <dir>` records
//! the digest of the manifest's `tool` section in the user's state directory. A changed `tool`
//! section is not trusted until it is trusted again. A tool a manifest inherits from its base pack
//! is the base's `tool` section with the canonical base directory it runs in: its digest, recorded
//! for the extending pack's directory, covers both. A program inside a pack is run only where it
//! resolves inside its tool root. The tool answers in the pack's own format;
//! the manifest's adapter maps that answer (`crate::adapter`).

use crate::adapter::{self, Compared, Exit, Mapped, Simulated};
use crate::graph::Graph;
use crate::group::Group;
use crate::manifest::{REFERENCE_PLACEHOLDER, SIMULATED_PLACEHOLDER, Tool};
use crate::pack::Pack;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

/// The format of the trust file.
pub const TRUST_FORMAT: &str = "metaspec-trust/1";

/// The schema of the trust file.
pub const TRUST_SCHEMA: &str = include_str!("../../../schema/metaspec-trust-1.schema.json");

/// The format of a check result.
pub const FINDINGS_FORMAT: &str = "metaspec-findings/1";

/// The schema of a check result.
pub const FINDINGS_SCHEMA: &str = include_str!("../../../schema/metaspec-findings-1.schema.json");

/// The name of the trust file in the state directory.
pub const TRUST_FILE: &str = "trust.json";

/// The deadline of one run when none is given.
pub const DEADLINE: Duration = Duration::from_secs(30);

/// The user's state directory of metaspec: `$XDG_STATE_HOME/metaspec`, else
/// `$HOME/.local/state/metaspec` (the home directory of [`crate::paths::home`]).
pub fn state_dir() -> Option<PathBuf> {
    if let Some(dir) = std::env::var_os("XDG_STATE_HOME").filter(|d| !d.is_empty()) {
        return Some(PathBuf::from(dir).join("metaspec"));
    }
    crate::paths::home().map(|home| PathBuf::from(home).join(".local/state/metaspec"))
}

/// The digest of a manifest's `tool` section: SHA-256 of its JSON, `sha256:<hex>`.
pub fn digest(tool: &Tool) -> String {
    let text = serde_json::to_string(tool).unwrap_or_default();
    let hash = Sha256::digest(text.as_bytes());
    let hex: String = hash.iter().map(|b| format!("{b:02x}")).collect();
    format!("sha256:{hex}")
}

/// The trust file: per pack directory (resolved) the digest of the `tool` section the user
/// trusted.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TrustFile {
    pub format: String,
    pub packs: BTreeMap<String, String>,
}

fn read_trust(state: &Path) -> TrustFile {
    std::fs::read_to_string(state.join(TRUST_FILE))
        .ok()
        .and_then(|text| serde_json::from_str::<TrustFile>(&text).ok())
        .filter(|file| file.format == TRUST_FORMAT)
        .unwrap_or_else(|| TrustFile {
            format: TRUST_FORMAT.to_string(),
            packs: BTreeMap::new(),
        })
}

/// Records that the user trusts the `tool` section of the pack in `root`. Returns the digest.
pub fn trust(state: &Path, root: &Path, tool: &Tool) -> Result<String, String> {
    let mut file = read_trust(state);
    let digest = digest(tool);
    file.packs
        .insert(root.to_string_lossy().into_owned(), digest.clone());
    std::fs::create_dir_all(state)
        .map_err(|e| format!("{} cannot be made: {e}", state.display()))?;
    let text = serde_json::to_string_pretty(&file).map_err(|e| e.to_string())?;
    let partial = state.join(format!("{TRUST_FILE}.{}.tmp", std::process::id()));
    std::fs::write(&partial, format!("{text}\n"))
        .map_err(|e| format!("{} cannot be written: {e}", partial.display()))?;
    std::fs::rename(&partial, state.join(TRUST_FILE))
        .map_err(|e| format!("the trust file cannot be written: {e}"))?;
    Ok(digest)
}

/// Whether the user trusts this `tool` section of the pack in `root`.
pub fn trusted(state: &Path, root: &Path, tool: &Tool) -> bool {
    read_trust(state).packs.get(root.to_string_lossy().as_ref()) == Some(&digest(tool))
}

/// What one run of the tool came to.
#[derive(Debug, Clone, PartialEq)]
pub enum Answer {
    /// The tool ended by itself; the adapter reads its exit code and stdout.
    Exited(Exit),
    /// The run went over its deadline and was killed.
    TimedOut(Duration),
    /// The tool could not be started or waited for.
    Failed(String),
}

/// How long the pipes of a run that exited are read at least, past its deadline if need be.
const PIPE_GRACE: Duration = Duration::from_millis(50);

/// One pipe of a run, read by a thread into a buffer.
struct Reader {
    thread: std::thread::JoinHandle<()>,
    bytes: Arc<Mutex<Vec<u8>>>,
}

impl Reader {
    /// The bytes read once the pipe closed, or what was read by `until`.
    fn take_until(self, until: Instant) -> Vec<u8> {
        while !self.thread.is_finished() && Instant::now() < until {
            std::thread::sleep(Duration::from_millis(2));
        }
        if self.thread.is_finished() {
            let _ = self.thread.join();
        }
        std::mem::take(&mut *self.bytes.lock().unwrap_or_else(|e| e.into_inner()))
    }
}

/// Runs `<argv> <args>` with the pack directory as working directory, no stdin, and kills it
/// with everything it started when it runs over `deadline`. When it exits by itself, what it
/// started and left in its process group is killed, and its pipes are read no longer than up to
/// the deadline.
pub fn run(root: &Path, argv: &[String], args: &[&str], deadline: Duration) -> Answer {
    let Some((program, prefix)) = argv.split_first() else {
        return Answer::Failed(String::from("tool.run is empty"));
    };
    let program = if program.contains('/') {
        root.join(program).to_string_lossy().into_owned()
    } else {
        program.clone()
    };
    let mut command = Command::new(&program);
    command
        .args(prefix)
        .args(args)
        .current_dir(root)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let mut child = match Group::isolate(&mut command).spawn() {
        Ok(child) => child,
        Err(error) => return Answer::Failed(format!("{program} cannot be started: {error}")),
    };
    let group = Group::of(&child);
    // Each pipe is read into a shared buffer, so that what was read can be taken while a
    // process that left the group still holds the pipe open.
    let reader = |pipe: Option<Box<dyn Read + Send>>| {
        let bytes = Arc::new(Mutex::new(Vec::new()));
        let into = Arc::clone(&bytes);
        let thread = std::thread::spawn(move || {
            let Some(mut pipe) = pipe else { return };
            let mut chunk = [0u8; 8192];
            loop {
                match pipe.read(&mut chunk) {
                    Ok(0) => break,
                    Ok(n) => into
                        .lock()
                        .unwrap_or_else(|e| e.into_inner())
                        .extend_from_slice(&chunk[..n]),
                    Err(e) if e.kind() == std::io::ErrorKind::Interrupted => continue,
                    Err(_) => break,
                }
            }
        });
        Reader { thread, bytes }
    };
    let stdout = reader(
        child
            .stdout
            .take()
            .map(|p| Box::new(p) as Box<dyn Read + Send>),
    );
    let stderr = reader(
        child
            .stderr
            .take()
            .map(|p| Box::new(p) as Box<dyn Read + Send>),
    );
    let start = Instant::now();
    let status = loop {
        match child.try_wait() {
            Ok(Some(status)) => break Some(status),
            Ok(None) if start.elapsed() >= deadline => break None,
            Ok(None) => std::thread::sleep(Duration::from_millis(5)),
            Err(error) => return Answer::Failed(format!("the run cannot be waited for: {error}")),
        }
    };
    // After the leader exited, this kills what it started and left in its group, so that nothing
    // of the run holds its pipes.
    let kill_group = || group.kill();
    let Some(status) = status else {
        kill_group();
        let _ = child.wait();
        // The answer of a killed run is not read; a reader still held by a process that left
        // the group ends when that process closes the pipe.
        drop((stdout, stderr));
        return Answer::TimedOut(deadline);
    };
    kill_group();
    // A process that left the group may hold a pipe open: the pipes are read up to the run's
    // deadline (and for at least PIPE_GRACE after the exit, so that the last bytes the tool
    // wrote are read), and what was read by then is the answer.
    let until = (start + deadline).max(Instant::now() + PIPE_GRACE);
    let out = stdout.take_until(until);
    let err = stderr.take_until(until);
    Answer::Exited(Exit {
        code: status.code(),
        stdout: out,
        stderr: String::from_utf8_lossy(&err)
            .lines()
            .next()
            .unwrap_or("")
            .trim_end()
            .to_string(),
    })
}

/// One finding of a check: a rule, whether it is a gate, what it is about, a sentence.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Finding {
    pub rule: String,
    pub gate: bool,
    /// `part:<id>`, `link:<id>` or `document`.
    pub subject: String,
    pub message: String,
    /// The tool did not run the rule on the document (the adapter's `not_run`): no break of it,
    /// never gated. Not written when false.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub not_run: bool,
    /// The named texts the finding list's `fields` read from the entry. Not written when empty.
    #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub fields: std::collections::BTreeMap<String, String>,
    /// An outcome beyond a break (D610): the tool could not decide the rule, or it accepts the
    /// break. Never with `gate`. Not written when none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub outcome: Option<Outcome>,
}

/// The outcome of a finding beyond a break (D610), the finding's `outcome` in
/// `metaspec-findings/1`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Outcome {
    /// The tool could not decide the rule on the document.
    Unknown,
    /// The tool accepts the break.
    Excepted,
}

impl Outcome {
    /// The word a page writes for it, as in the format.
    pub fn word(self) -> &'static str {
        match self {
            Outcome::Unknown => "unknown",
            Outcome::Excepted => "excepted",
        }
    }
}

/// What a subject names.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Subject<'a> {
    Part(&'a str),
    Link(&'a str),
    Document,
}

impl Finding {
    pub fn subject(&self) -> Subject<'_> {
        if let Some(id) = self.subject.strip_prefix("part:") {
            Subject::Part(id)
        } else if let Some(id) = self.subject.strip_prefix("link:") {
            Subject::Link(id)
        } else {
            Subject::Document
        }
    }
}

/// A check result, `metaspec-findings/1`: what the adapter reads from the tool's answer.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Findings {
    pub format: String,
    pub valid: bool,
    pub findings: Vec<Finding>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub counts: Option<BTreeMap<String, u64>>,
    /// KPI values of the document as the tool measured it, by KPI id.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kpis: Option<BTreeMap<String, serde_json::Number>>,
}

/// Validates a check result against `metaspec-findings/1` and decodes it.
pub fn findings(value: &Value) -> Result<Findings, String> {
    if let Some(format) = value.get("format").and_then(Value::as_str)
        && format != FINDINGS_FORMAT
    {
        return Err(format!(
            "the result is in {format}; this metaspec reads {FINDINGS_FORMAT}"
        ));
    }
    let schema: Value = serde_json::from_str(FINDINGS_SCHEMA).expect("the findings schema is JSON");
    let validator = jsonschema::validator_for(&schema).expect("the findings schema compiles");
    let errors: Vec<String> = validator
        .iter_errors(value)
        .take(5)
        .map(|e| format!("at {}: {e}", e.instance_path()))
        .collect();
    if !errors.is_empty() {
        return Err(format!(
            "the answer is no {FINDINGS_FORMAT}: {}",
            errors.join("; ")
        ));
    }
    serde_json::from_value(value.clone()).map_err(|e| e.to_string())
}

/// The state of the check of one document.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CheckState {
    /// The tool answered; the findings are its answer.
    Ran,
    /// The manifest names no tool.
    NoTool,
    /// The tool has no verb `check`.
    NoCheck,
    /// The user has not trusted this `tool` section of the pack.
    NotTrusted,
    /// The run went over its deadline and was killed.
    TimedOut,
    /// The tool refused the document: its answer holds the text the adapter's `error` points at.
    Refused,
    /// The tool could not be started, or its answer is not what the adapter declares.
    Failed,
}

/// The check of one document.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Check {
    pub state: CheckState,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub result: Option<Findings>,
}

impl Check {
    fn without(state: CheckState, message: impl Into<String>) -> Check {
        Check {
            state,
            message: Some(message.into()),
            result: None,
        }
    }

    /// The findings, none when the tool did not answer.
    pub fn findings(&self) -> &[Finding] {
        self.result.as_ref().map_or(&[], |r| r.findings.as_slice())
    }
}

/// Checks one document of a loaded pack with the pack's tool, when the manifest declares the
/// verb `check` and the user trusts the tool (`state` is the state directory; none trusts
/// nothing): runs `<tool.run> <args> <document>` and maps the answer with the manifest's
/// adapter. `graph` is the document as metaspec drew it. The arguments are those of the class
/// that holds the document and the place of its result ([`Pack::class_of`],
/// [`crate::manifest::CheckAdapter::for_class`]).
pub fn check(
    pack: &Pack,
    document: &str,
    graph: Option<&Graph>,
    state: Option<&Path>,
    deadline: Duration,
) -> Check {
    check_as(
        pack,
        pack.class_of(document),
        document,
        graph,
        state,
        deadline,
    )
}

/// Checks one file as a document of the class `class` (none: of no class, with the adapter's
/// `args`), as [`check`] does; a search checks its candidates, which no class holds, as
/// documents of the class of the document it varies.
pub fn check_as(
    pack: &Pack,
    class: Option<&str>,
    document: &str,
    graph: Option<&Graph>,
    state: Option<&Path>,
    deadline: Duration,
) -> Check {
    let Some(tool) = &pack.manifest.tool else {
        return Check::without(CheckState::NoTool, "the manifest names no tool");
    };
    let Some(spec) = &tool.verbs.check else {
        return Check::without(CheckState::NoCheck, "the manifest declares no verb check");
    };
    let spec = match class {
        Some(class) => spec.for_class(class),
        None => spec.clone(),
    };
    let answer = match launch(pack, tool, &spec.args, &[document], state, deadline) {
        Ok(answer) => answer,
        Err((state, why)) => return Check::without(state, why),
    };
    match answer {
        Answer::Exited(exit) => match adapter::check(&spec, &exit, graph) {
            Mapped::Findings(result) => Check {
                state: CheckState::Ran,
                message: None,
                result: Some(result),
            },
            Mapped::Refused(error) => Check::without(CheckState::Refused, error),
            Mapped::Failed(why) => Check::without(CheckState::Failed, why),
        },
        Answer::TimedOut(after) => Check::without(
            CheckState::TimedOut,
            format!(
                "the check ran over its deadline of {} s and was killed",
                after.as_secs_f64()
            ),
        ),
        Answer::Failed(why) => Check::without(CheckState::Failed, why),
    }
}

/// The simulation of one document: its state as a check's, why it did not answer, the KPI
/// values it answered, and the answer they were read from.
#[derive(Debug, Clone, PartialEq)]
pub struct Simulation {
    pub state: CheckState,
    pub message: Option<String>,
    pub values: Option<adapter::Values>,
    /// The answer of the document as the tool gave it, when it answered values: stdout of its
    /// run, or its entry of a batch run written as JSON. A compare reads it ([`compare`]).
    pub answer: Option<Vec<u8>>,
}

impl Simulation {
    fn without(state: CheckState, message: impl Into<String>) -> Simulation {
        Simulation {
            state,
            message: Some(message.into()),
            values: None,
            answer: None,
        }
    }
}

/// Simulates one document of a loaded pack with the pack's tool, when the manifest declares the
/// verb `simulate` and the user trusts the tool, as [`check`] runs it: runs `<tool.run> <args>
/// <document>` and reads the KPI values of the answer with the manifest's simulate adapter.
pub fn simulate(
    pack: &Pack,
    document: &str,
    state: Option<&Path>,
    deadline: Duration,
) -> Simulation {
    let Some(tool) = &pack.manifest.tool else {
        return Simulation::without(CheckState::NoTool, "the manifest names no tool");
    };
    let Some(spec) = &tool.verbs.simulate else {
        return Simulation::without(CheckState::Failed, "the manifest declares no verb simulate");
    };
    let answer = match launch(pack, tool, &spec.args, &[document], state, deadline) {
        Ok(answer) => answer,
        Err((state, why)) => return Simulation::without(state, why),
    };
    match answer {
        Answer::Exited(exit) => match adapter::simulate(spec, &exit) {
            Simulated::Values(values) => Simulation {
                state: CheckState::Ran,
                message: None,
                values: Some(values),
                answer: result_at(&exit.stdout, &spec.at),
            },
            Simulated::Refused(error) => Simulation::without(CheckState::Refused, error),
            Simulated::Failed(why) => Simulation::without(CheckState::Failed, why),
        },
        Answer::TimedOut(after) => Simulation::without(
            CheckState::TimedOut,
            format!(
                "the simulation ran over its deadline of {} s and was killed",
                after.as_secs_f64()
            ),
        ),
        Answer::Failed(why) => Simulation::without(CheckState::Failed, why),
    }
}

/// Checks many documents of a loaded pack in one run of the pack's tool, when the manifest
/// declares the verb `check` with its `batch` and the user trusts the tool: runs `<tool.run>
/// <batch.args> <document> ...` and maps each entry of the answer with the manifest's adapter
/// ([`adapter::check_batch`]). `documents` are the documents with each one's graph, as
/// metaspec drew it. One check per document, in their order: a run that timed out, failed or
/// whose answer is not what the batch declares gives every document that state and message.
pub fn check_batch(
    pack: &Pack,
    documents: &[(&str, Option<&Graph>)],
    state: Option<&Path>,
    deadline: Duration,
) -> Vec<Check> {
    let every = |state: CheckState, why: String| {
        documents
            .iter()
            .map(|_| Check::without(state, why.clone()))
            .collect()
    };
    let Some(tool) = &pack.manifest.tool else {
        return every(
            CheckState::NoTool,
            String::from("the manifest names no tool"),
        );
    };
    let Some(spec) = &tool.verbs.check else {
        return every(
            CheckState::NoCheck,
            String::from("the manifest declares no verb check"),
        );
    };
    let Some(batch) = &spec.batch else {
        return every(
            CheckState::Failed,
            String::from("the check adapter declares no batch"),
        );
    };
    let paths: Vec<&str> = documents.iter().map(|(d, _)| *d).collect();
    let graphs: Vec<Option<&Graph>> = documents.iter().map(|(_, g)| *g).collect();
    match launch(pack, tool, &batch.args, &paths, state, deadline) {
        Err((state, why)) => every(state, why),
        Ok(Answer::Exited(exit)) => match adapter::check_batch(spec, batch, &exit, &graphs) {
            Ok(mapped) => mapped
                .into_iter()
                .map(|m| match m {
                    Mapped::Findings(result) => Check {
                        state: CheckState::Ran,
                        message: None,
                        result: Some(result),
                    },
                    Mapped::Refused(error) => Check::without(CheckState::Refused, error),
                    Mapped::Failed(why) => Check::without(CheckState::Failed, why),
                })
                .collect(),
            Err(why) => every(CheckState::Failed, why),
        },
        Ok(Answer::TimedOut(after)) => every(
            CheckState::TimedOut,
            format!(
                "the check ran over its deadline of {} s and was killed",
                after.as_secs_f64()
            ),
        ),
        Ok(Answer::Failed(why)) => every(CheckState::Failed, why),
    }
}

/// Simulates many documents of a loaded pack in one run of the pack's tool, when the manifest
/// declares the verb `simulate` with its `batch` and the user trusts the tool, as
/// [`check_batch`] runs it: one simulation per document, in their order
/// ([`adapter::simulate_batch`]).
pub fn simulate_batch(
    pack: &Pack,
    documents: &[&str],
    state: Option<&Path>,
    deadline: Duration,
) -> Vec<Simulation> {
    let every = |state: CheckState, why: String| {
        documents
            .iter()
            .map(|_| Simulation::without(state, why.clone()))
            .collect()
    };
    let Some(tool) = &pack.manifest.tool else {
        return every(
            CheckState::NoTool,
            String::from("the manifest names no tool"),
        );
    };
    let Some(spec) = &tool.verbs.simulate else {
        return every(
            CheckState::Failed,
            String::from("the manifest declares no verb simulate"),
        );
    };
    let Some(batch) = &spec.batch else {
        return every(
            CheckState::Failed,
            String::from("the simulate adapter declares no batch"),
        );
    };
    match launch(pack, tool, &batch.args, documents, state, deadline) {
        Err((state, why)) => every(state, why),
        Ok(Answer::Exited(exit)) => {
            // The entries the adapter read, each the answer of its document.
            let entries: Vec<Value> = serde_json::from_slice::<Value>(&exit.stdout)
                .ok()
                .and_then(|a| a.pointer(&batch.at).and_then(Value::as_array).cloned())
                .unwrap_or_default();
            match adapter::simulate_batch(spec, batch, &exit, documents.len()) {
                Ok(read) => read
                    .into_iter()
                    .enumerate()
                    .map(|(n, s)| match s {
                        Simulated::Values(values) => Simulation {
                            state: CheckState::Ran,
                            message: None,
                            values: Some(values),
                            answer: entries.get(n).and_then(|e| serde_json::to_vec(e).ok()),
                        },
                        Simulated::Refused(error) => {
                            Simulation::without(CheckState::Refused, error)
                        }
                        Simulated::Failed(why) => Simulation::without(CheckState::Failed, why),
                    })
                    .collect(),
                Err(why) => every(CheckState::Failed, why),
            }
        }
        Ok(Answer::TimedOut(after)) => every(
            CheckState::TimedOut,
            format!(
                "the simulation ran over its deadline of {} s and was killed",
                after.as_secs_f64()
            ),
        ),
        Ok(Answer::Failed(why)) => every(CheckState::Failed, why),
    }
}

/// The compare of one document's simulation with a reference: its state as a check's, why it did
/// not answer, and the figures it answered.
#[derive(Debug, Clone, PartialEq)]
pub struct Comparison {
    pub state: CheckState,
    pub message: Option<String>,
    pub distances: Option<Vec<adapter::Distance>>,
}

impl Comparison {
    fn without(state: CheckState, message: impl Into<String>) -> Comparison {
        Comparison {
            state,
            message: Some(message.into()),
            distances: None,
        }
    }
}

/// Compares the simulation of one document of a loaded pack with `reference` (a path inside the
/// pack) with the pack's tool, when the manifest declares the verb `compare` and the user trusts
/// the tool: writes `answer`, the simulation's answer, into a new file in `dir`, runs `<tool.run>
/// <args>` with [`REFERENCE_PLACEHOLDER`] and [`SIMULATED_PLACEHOLDER`] replaced in each
/// argument and no document appended, reads the figures of its answer with the manifest's
/// compare adapter, and removes the file.
pub fn compare(
    pack: &Pack,
    reference: &str,
    answer: &[u8],
    dir: &Path,
    state: Option<&Path>,
    deadline: Duration,
) -> Comparison {
    let Some(tool) = &pack.manifest.tool else {
        return Comparison::without(CheckState::NoTool, "the manifest names no tool");
    };
    let Some(spec) = &tool.verbs.compare else {
        return Comparison::without(CheckState::Failed, "the manifest declares no verb compare");
    };
    let file = match write_new(dir, answer) {
        Ok(file) => file,
        Err(e) => {
            return Comparison::without(
                CheckState::Failed,
                format!("the answer of the simulation cannot be written: {e}"),
            );
        }
    };
    let reference = named(pack, reference);
    let simulated = file.to_string_lossy().into_owned();
    let args: Vec<String> = spec
        .args
        .iter()
        .map(|a| {
            filled(
                a,
                &[
                    (REFERENCE_PLACEHOLDER, reference.as_str()),
                    (SIMULATED_PLACEHOLDER, simulated.as_str()),
                ],
            )
        })
        .collect();
    let ran = launch(pack, tool, &args, &[], state, deadline);
    let _ = std::fs::remove_file(&file);
    match ran {
        Err((state, why)) => Comparison::without(state, why),
        Ok(Answer::Exited(exit)) => match adapter::compare(spec, &exit) {
            Compared::Distances(distances) => Comparison {
                state: CheckState::Ran,
                message: None,
                distances: Some(distances),
            },
            Compared::Failed(why) => Comparison::without(CheckState::Failed, why),
        },
        Ok(Answer::TimedOut(after)) => Comparison::without(
            CheckState::TimedOut,
            format!(
                "the compare ran over its deadline of {} s and was killed",
                after.as_secs_f64()
            ),
        ),
        Ok(Answer::Failed(why)) => Comparison::without(CheckState::Failed, why),
    }
}

/// The document's result in the answer of one simulate run, the value at the adapter's `at`,
/// written as JSON: what an entry of a batch run is, so the compare of a document is given the
/// same value whether its simulation ran alone or in a batch.
fn result_at(stdout: &[u8], at: &str) -> Option<Vec<u8>> {
    let answer: Value = serde_json::from_slice(stdout).ok()?;
    serde_json::to_vec(answer.pointer(at)?).ok()
}

/// `text` with each placeholder of `values` replaced by its value, in one pass from the left: a
/// value put in is never read again, so a value that holds a placeholder stays as it is.
fn filled(text: &str, values: &[(&str, &str)]) -> String {
    let mut out = String::new();
    let mut rest = text;
    'next: while !rest.is_empty() {
        for (placeholder, value) in values {
            if let Some(after) = rest.strip_prefix(placeholder) {
                out.push_str(value);
                rest = after;
                continue 'next;
            }
        }
        let c = rest.chars().next().expect("rest is not empty");
        out.push(c);
        rest = &rest[c.len_utf8()..];
    }
    out
}

/// Writes `bytes` into a file of `dir` that did not exist, `simulated-<n>.json`, and returns
/// its path.
fn write_new(dir: &Path, bytes: &[u8]) -> std::io::Result<PathBuf> {
    use std::io::Write;
    for n in 0u32.. {
        let path = dir.join(format!("simulated-{n}.json"));
        match std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&path)
        {
            Ok(mut file) => {
                file.write_all(bytes)?;
                return Ok(path);
            }
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(e),
        }
    }
    Err(std::io::Error::other("no free file name"))
}

/// A path relative to the pack as the tool is given it: as it is, or by its whole path when an
/// inherited tool runs in the base pack's directory.
fn named(pack: &Pack, path: &str) -> String {
    if pack.tool_root() != pack.root {
        pack.root.join(path).to_string_lossy().into_owned()
    } else {
        path.to_string()
    }
}

/// Runs the pack's tool for one verb with its arguments `verb_args` and the documents, or the
/// state and message of what stops it first: a tool that is not trusted, or a program that
/// resolves outside its tool root.
fn launch(
    pack: &Pack,
    tool: &Tool,
    verb_args: &[String],
    documents: &[&str],
    state: Option<&Path>,
    deadline: Duration,
) -> Result<Answer, (CheckState, String)> {
    if !state.is_some_and(|s| trusted(s, &pack.root, tool)) {
        return Err((
            CheckState::NotTrusted,
            String::from("the pack's tool is not trusted; metaspec trust trusts it"),
        ));
    }
    let root = pack.tool_root();
    // A program inside the pack (its path has a slash) is run only where it resolves inside its
    // tool root, links followed: the pack's own directory, or the base pack's for an inherited
    // tool.
    if let Some(program) = tool.run.first().filter(|p| p.contains('/'))
        && let Ok(resolved) = root.join(program).canonicalize()
        && !resolved.starts_with(root)
    {
        let which = match &pack.base {
            Some(base) if base.inherited.tool => format!("the base pack {}", base.pack),
            _ => format!("the pack {}", pack.manifest.pack),
        };
        return Err((
            CheckState::Failed,
            format!("{program} resolves to a place outside {which}; it is not run"),
        ));
    }
    // An inherited tool runs in the base pack's directory; a document is the extending pack's,
    // so it is named by its whole path.
    let named: Vec<String> = documents.iter().map(|d| named(pack, d)).collect();
    let mut args: Vec<&str> = verb_args.iter().map(String::as_str).collect();
    args.extend(named.iter().map(String::as_str));
    Ok(run(root, &tool.run, &args, deadline))
}
